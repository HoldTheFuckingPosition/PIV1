//! One protected SPL/Jito deposit of already recognized historical SOL.
//! Prevalidated zero-fee conversion is coupled to exact CPI effects. The optional
//! D-087 Testnet experiment records a real initial one-lamport shortfall without
//! reducing HWM or taking pending assets, rent, carry or Token-native quarantine.
use std::rc::Rc;
use anchor_lang::{prelude::{AccountInfo, Clock, Pubkey, Rent, SolanaSysvar}, solana_program::{
    entrypoint::ProgramResult, instruction::Instruction, program::invoke_signed,
    program_error::ProgramError, program_pack::Pack, system_instruction, system_program}};
use solana_sha256_hasher::hashv;
use spl_token::state::Multisig;
use crate::{accounts::{authenticate_fixed_accounts, rent_floor, seeds, FixedAccountInfos},
    errors::Piv1Error, events::{InitialContributionsBootstrapped, PendingSolStaked, SponsoredSolStaked},
    initial_bootstrap_execution::{AccountRecord, Movement, execute_movements, plan_initial, verify_records},
    instruction_errors::{piv1_error_code, protocol_program_error, HOST_RUNTIME_UNAVAILABLE_CODE},
    instructions::stake_pending_sol::{SponsoredStakeParameters, StakePendingSolParameters},
    integrations::{jito_deposit::{self, NativeDeposit}, jito_identity::{authenticate_jito_identity,
        AuthenticatedJitoIdentity, DeclaredJitoKeys, JitoIdentityAccountInfos}},
    state::{principal_deposit::{record_with_profile, sponsored_correction}, PivConfig},
    state_persistence::{commit_state_writes, PreparedStateWrite, StateEnvelope}};

const AUTHORITY: usize = 9;
const MINT: usize = 10;
const SYSTEM: usize = 11;
const TOKEN: usize = 12;
const PROTOCOL: usize = 13;
const POOL: usize = 14;
const LIST: usize = 15;
const RESERVE: usize = 16;
const MANAGER: usize = 17;

pub fn process_instruction(program: &Pubkey, accounts: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    dispatch(program, accounts, data, None, cfg!(target_os = "solana"), Clock::get, Rent::get,
        |ix, a, seeds| invoke_signed(ix, a, seeds), |event, _, _| anchor_lang::emit!(event))
}

/// Only a direct instruction binds the external transaction signer's consent
/// to this exact amount and cap. A CPI cannot reuse a forwarded signer.
pub(crate) fn process_sponsored(program: &Pubkey, a: &[AccountInfo<'_>], data: &[u8]) -> ProgramResult {
    let request = SponsoredStakeParameters::decode(data)?;
    if cfg!(target_os = "solana") && anchor_lang::solana_program::instruction::get_stack_height() != 1 {
        return Err(ProgramError::InvalidArgument);
    }
    dispatch(program, a, data, Some(request), cfg!(target_os = "solana"), Clock::get, Rent::get,
        |ix, infos, seeds| invoke_signed(ix, infos, seeds), |_, initial, event| {
            if let Some(initial) = initial { anchor_lang::emit!(initial); }
            if let Some(event) = event { anchor_lang::emit!(event); }
        })
}

/// Host effects only. Discard failed staged worlds, including any CPI effects.
#[cfg(not(target_os = "solana"))]
pub fn process_instruction_with_host_callbacks<'info>(
    program: &Pubkey, accounts: &[AccountInfo<'info>], data: &[u8],
    get_clock: impl FnOnce() -> Result<Clock, ProgramError>, get_rent: impl FnOnce() -> Result<Rent, ProgramError>,
    invoke: impl FnMut(&Instruction, &[AccountInfo<'info>], &[&[&[u8]]]) -> ProgramResult,
    emit: impl FnOnce(PendingSolStaked),
) -> ProgramResult {
    dispatch(program, accounts, data, None, true, get_clock, get_rent, invoke, |event, _, _| emit(event))
}

#[cfg(not(target_os = "solana"))]
pub fn process_sponsored_with_host_callbacks<'info>(
    program: &Pubkey, accounts: &[AccountInfo<'info>], data: &[u8],
    get_clock: impl FnOnce() -> Result<Clock, ProgramError>, get_rent: impl FnOnce() -> Result<Rent, ProgramError>,
    invoke: impl FnMut(&Instruction, &[AccountInfo<'info>], &[&[&[u8]]]) -> ProgramResult,
    emit: impl FnOnce(Option<InitialContributionsBootstrapped>, SponsoredSolStaked),
) -> ProgramResult {
    dispatch(program, accounts, data, Some(SponsoredStakeParameters::decode(data)?), true, get_clock, get_rent,
        invoke, |_, initial, sponsored| emit(initial, sponsored.expect("sponsored request")))
}
fn error(value: Piv1Error) -> ProgramError { ProgramError::Custom(piv1_error_code(value)) }
fn overflow() -> ProgramError { error(Piv1Error::ArithmeticOverflow) }

#[allow(clippy::too_many_arguments)]
fn dispatch<'info>(program: &Pubkey, a: &[AccountInfo<'info>], data: &[u8], sponsored: Option<SponsoredStakeParameters>,
    available: bool, get_clock: impl FnOnce() -> Result<Clock, ProgramError>, get_rent: impl FnOnce() -> Result<Rent, ProgramError>,
    mut invoke: impl FnMut(&Instruction, &[AccountInfo<'info>], &[&[&[u8]]]) -> ProgramResult,
    emit: impl FnOnce(PendingSolStaked, Option<InitialContributionsBootstrapped>, Option<SponsoredSolStaked>),
) -> ProgramResult {
    let request = match sponsored {
        Some(params) => params.placement,
        None => StakePendingSolParameters::decode(data)?,
    };
    let extra = if sponsored.is_some() { 2 } else { 0 };
    if a.len() < 19 + extra { return Err(ProgramError::NotEnoughAccountKeys); }
    if a.len() > 20 + extra { return Err(ProgramError::InvalidArgument); }
    if !available { return Err(ProgramError::Custom(HOST_RUNTIME_UNAVAILABLE_CODE)); }
    let clock = get_clock()?; let rent = get_rent()?; distinct(a)?;
    let mut prepared = prepare(program, &clock, &rent, a, request, sponsored)?;
    let p = prepared.as_mut();
    preflight_borrows(a, p.referrer, sponsored.is_some(), p.initial.is_some())?;
    execute_movements(a, &mut p.records, &p.movements, true, &mut invoke)?;
    if let Some(event) = p.sponsored {
        let amount = event.correction_lamports;
        if amount != 0 {
            let source = p.referrer + 3;
            let ix = system_instruction::transfer(a[source].key, a[3].key, amount);
            invoke(&ix, &[a[source].clone(), a[3].clone(), a[SYSTEM].clone()], &[])?;
            p.records[source].lamports = p.records[source].lamports.checked_sub(amount)
                .ok_or(ProgramError::InsufficientFunds)?;
            p.records[3].lamports = p.records[3].lamports.checked_add(amount).ok_or(overflow())?;
            verify_records(a, &p.records, true)?;
        }
    }
    let infos = [POOL, p.referrer + 1, RESERVE, 3, 7, MANAGER, p.referrer, MINT, SYSTEM, TOKEN, PROTOCOL]
        .into_iter().map(|index| a[index].clone()).collect::<Vec<_>>();
    let bump = [p.bump]; let signer = [seeds::PRINCIPAL_SOL, &bump];
    invoke(&p.instruction, &infos, &[&signer])?;
    for (index, record) in p.final_records.drain(..) { p.records[index] = record; }
    for (account, expected) in a.iter().zip(&p.records) {
        if AccountRecord::read(account)? != *expected { return Err(error(Piv1Error::PrincipalDepositObservationMismatch)); }
    }
    // Old historical fields still describe pre-CPI custody until commit.
    let authenticated = authenticate_fixed_accounts(program, &rent, roles(a)).map_err(error)?;
    let _ = protocol_identity(authenticated.config(), a, p.referrer)?;
    commit_state_writes(program, &rent, [(&p.write, &a[0])]).map_err(error)?;
    emit(p.event, p.initial, p.sponsored);
    Ok(())
}
fn roles<'a, 'info>(a: &'a [AccountInfo<'info>]) -> FixedAccountInfos<'a, 'info> {
    FixedAccountInfos { config: &a[0], active_distribution: &a[1], pending_sol: &a[2], principal_sol: &a[3],
        operational_sol: &a[4], distribution_escrow: &a[5], kif_sol: &a[6], principal_jito: &a[7], pending_jito: &a[8] }
}
fn distinct(a: &[AccountInfo<'_>]) -> ProgramResult {
    for (index, account) in a.iter().enumerate() {
        if a[index + 1..].iter().any(|other| account.key == other.key
            || Rc::ptr_eq(&account.data, &other.data) || Rc::ptr_eq(&account.lamports, &other.lamports)) {
            return Err(error(Piv1Error::AccountAlias));
        }
    }
    Ok(())
}
/// Hash an exact patch without copying a caller-sized pool allocation or tail.
fn patched_hash(a: &AccountInfo<'_>, offset: usize, replacement: &[u8]) -> Result<[u8; 32], ProgramError> {
    let data = a.try_borrow_data().map_err(|_| error(Piv1Error::AccountBorrowFailed))?;
    let end = offset.checked_add(replacement.len()).ok_or(overflow())?;
    if end > data.len() { return Err(error(Piv1Error::InvalidAccountSize)); }
    Ok(hashv(&[&data[..offset], replacement, &data[end..]]).to_bytes())
}
struct PreparedDeposit {
    instruction: Instruction, records: Vec<AccountRecord>, referrer: usize, bump: u8,
    final_records: Vec<(usize, AccountRecord)>,
    movements: Vec<Movement>, initial: Option<InitialContributionsBootstrapped>,
    sponsored: Option<SponsoredSolStaked>,
    write: PreparedStateWrite, event: PendingSolStaked,
}
#[inline(never)]
fn prepare(program: &Pubkey, clock: &Clock, rent: &Rent, a: &[AccountInfo<'_>], request: StakePendingSolParameters,
    sponsored: Option<SponsoredStakeParameters>)
    -> Result<Box<PreparedDeposit>, ProgramError>
{
    let authenticated = authenticate_fixed_accounts(program, rent, roles(a)).map_err(error)?;
    let c = authenticated.config(); let shared = c.manager_fee_account == c.referrer_token_account;
    let count = (if shared { 19 } else { 20 }) + if sponsored.is_some() { 2 } else { 0 };
    if a.len() < count { return Err(ProgramError::NotEnoughAccountKeys); }
    if a.len() > count { return Err(ProgramError::InvalidArgument); }
    let referrer = if shared { MANAGER } else { 18 };
    let mut before = authenticated.principal_deposit_observation().map_err(error)?;
    let protocol = protocol_identity(c, a, referrer)?;
    validate_extra_accounts(c, &protocol, rent, a, referrer)?;
    let profile = NativeDeposit { program, protocol: &protocol, epoch: clock.epoch, amount: request.native_lamports,
        minimum: request.caller_minimum_pool_tokens_out, slippage: c.configured_slippage_bps };
    let minted = profile.minted().map_err(error)?;
    let mut next = Box::new(c.clone());
    let records = a.iter().map(AccountRecord::read).collect::<Result<Vec<_>, _>>()?;
    let (movements, initial) = if sponsored.is_some_and(|p| p.bootstrap) {
        let (staged, movements, event) = plan_initial(&mut next, authenticated.distribution(),
            before, &protocol, clock, a, &records)?;
        if event.integrated_sol_lamports != request.native_lamports {
            return Err(error(Piv1Error::InvalidBootstrapState));
        }
        before = staged;
        (movements, Some(event))
    } else { (Vec::new(), None) };
    let correction = if let Some(params) = sponsored {
        let pool = protocol.pool();
        let amount = sponsored_correction(pool.total_lamports(), pool.pool_token_supply(),
            next.accounted_historical_jitosol_units, next.accounted_historical_sol_lamports,
            request.native_lamports, minted, params.maximum_sponsor_lamports).map_err(error)?;
        authenticate_sponsor(program, c, &protocol, rent, &a[referrer + 2], &a[referrer + 3], amount)?;
        Some(amount)
    } else { None };
    let mut after = before;
    after.principal_sol.lamports = after.principal_sol.lamports.checked_add(correction.unwrap_or(0))
        .ok_or(overflow())?.checked_sub(request.native_lamports)
        .ok_or(error(Piv1Error::PrincipalDepositExceedsQueue))?;
    after.principal_jitosol_units = after.principal_jitosol_units.checked_add(minted).ok_or(overflow())?;
    let result = record_with_profile(&mut next, authenticated.distribution(), before, after, &profile, correction).map_err(error)?;
    let minimum = profile.protected_output(result.minted_jitosol_units).map_err(error)?;
    let (total_after, supply_after, mint_after) = profile.after().map_err(error)?;
    let mut expected = records.clone();
    expected[3].lamports = after.principal_sol.lamports;
    expected[RESERVE].lamports = expected[RESERVE].lamports.checked_add(request.native_lamports).ok_or(overflow())?;
    expected[7].data_hash = patched_hash(&a[7], 64, &after.principal_jitosol_units.to_le_bytes())?;
    expected[MINT].data_hash = patched_hash(&a[MINT], 36, &mint_after.to_le_bytes())?;
    // The pinned Borsh prefix has eight public keys and one bump after its tag;
    // total_lamports/supply occupy258..274, before every variable-size Option.
    let mut balances = [0; 16]; balances[..8].copy_from_slice(&total_after.to_le_bytes());
    balances[8..].copy_from_slice(&supply_after.to_le_bytes());
    expected[POOL].data_hash = patched_hash(&a[POOL], 258, &balances)?;
    let instruction = jito_deposit::instruction(*a[PROTOCOL].key, *a[POOL].key, *a[referrer + 1].key,
        *a[RESERVE].key, *a[3].key, *a[7].key, *a[MANAGER].key, *a[referrer].key, *a[MINT].key,
        request.native_lamports, minimum);
    let write = PreparedStateWrite::new(program, *a[0].key, StateEnvelope::config(c).map_err(error)?,
        StateEnvelope::config(&next).map_err(error)?).map_err(error)?;
    let final_records = [3, RESERVE, 7, MINT, POOL].into_iter().map(|i| (i, expected[i].clone())).collect();
    let sponsored = sponsored.map(|params| SponsoredSolStaked {
        config: *a[0].key, sponsor: *a[referrer + 3].key,
        deposited_sol_lamports: result.deposited_sol_lamports, minted_jitosol_units: result.minted_jitosol_units,
        maximum_sponsor_lamports: params.maximum_sponsor_lamports, correction_lamports: correction.unwrap_or(0),
        historical_value_before_lamports: result.historical_value_before_lamports,
        historical_value_after_lamports: result.historical_value_after_lamports,
    });
    Ok(Box::new(PreparedDeposit { instruction, records, final_records, referrer, bump: c.bumps.principal_sol_queue,
        movements, initial, sponsored,
        write, event: PendingSolStaked { config: *a[0].key, deposited_sol_lamports: result.deposited_sol_lamports,
            minted_jitosol_units: result.minted_jitosol_units, historical_value_before_lamports: result.historical_value_before_lamports,
            historical_value_after_lamports: result.historical_value_after_lamports } }))
}
#[inline(never)]
fn protocol_identity(c: &PivConfig, a: &[AccountInfo<'_>], referrer: usize) -> Result<Box<AuthenticatedJitoIdentity>, ProgramError> {
    authenticate_jito_identity(&DeclaredJitoKeys { program: c.stake_pool_program, pool: c.stake_pool,
        validator_list: c.validator_list, reserve: c.reserve_stake, mint: c.jitosol_mint,
        manager_fee: c.manager_fee_account, referrer: c.referrer_token_account },
        JitoIdentityAccountInfos { program: &a[PROTOCOL], pool: &a[POOL], validator_list: &a[LIST],
            reserve: &a[RESERVE], mint: &a[MINT], manager_fee: &a[MANAGER], referrer: &a[referrer] })
        .map(Box::new).map_err(protocol_program_error)
}
fn validate_extra_accounts(c: &PivConfig, protocol: &AuthenticatedJitoIdentity, rent: &Rent,
    a: &[AccountInfo<'_>], referrer: usize) -> ProgramResult
{
    for (index, id) in [(SYSTEM, system_program::ID), (TOKEN, spl_token::ID)] {
        if a[index].key != &id || !a[index].executable { return Err(error(Piv1Error::InvalidProgramIdentity)); }
    }
    if a[AUTHORITY].key != &c.piv_authority { return Err(error(Piv1Error::InvalidAccountPda)); }
    if a[AUTHORITY].owner != &system_program::ID { return Err(error(Piv1Error::InvalidAccountOwner)); }
    if a[AUTHORITY].executable { return Err(error(Piv1Error::ExecutableAccount)); }
    if !a[AUTHORITY].try_borrow_data().map_err(|_| error(Piv1Error::AccountBorrowFailed))?.is_empty() {
        return Err(error(Piv1Error::InvalidAccountData));
    }
    let withdraw = &a[referrer + 1];
    if withdraw.key != &protocol.withdraw_authority() { return Err(error(Piv1Error::InvalidAccountPda)); }
    if withdraw.executable { return Err(error(Piv1Error::ExecutableAccount)); }
    // Token chooses multisig mode before ordinary PDA signer validation.
    let withdraw_data_len = withdraw.try_borrow_data().map_err(|_| error(Piv1Error::AccountBorrowFailed))?.len();
    if withdraw.owner == &spl_token::ID && withdraw_data_len == Multisig::LEN {
        return Err(error(Piv1Error::InvalidAccountData));
    }
    for index in [MINT, POOL, LIST, RESERVE, MANAGER, referrer] {
        let floor = rent_floor(rent, a[index].data_len()).map_err(error)?;
        if **a[index].try_borrow_lamports().map_err(|_| error(Piv1Error::AccountBorrowFailed))? < floor {
            return Err(error(Piv1Error::AccountRentDeficit));
        }
    }
    Ok(())
}
fn preflight_borrows(a: &[AccountInfo<'_>], referrer: usize, sponsored: bool, initial: bool) -> ProgramResult {
    let mut required = [false; 22];
    if sponsored { required[referrer + 3] = true; }
    if initial { required[2] = true; required[8] = true; }
    for index in [0, 3, 7, MINT, POOL, RESERVE, MANAGER, referrer] { required[index] = true; }
    let mut data = Vec::with_capacity(8); let mut lamports = Vec::with_capacity(8);
    for (index, account) in a.iter().enumerate() { if required[index] {
        if !account.is_writable { return Err(error(Piv1Error::AccountNotWritable)); }
        data.push(account.try_borrow_mut_data().map_err(|_| error(Piv1Error::AccountBorrowFailed))?);
        lamports.push(account.try_borrow_mut_lamports().map_err(|_| error(Piv1Error::AccountBorrowFailed))?);
    } }
    Ok(())
}

#[inline(never)]
fn authenticate_sponsor(
    program: &Pubkey, config: &PivConfig, protocol: &AuthenticatedJitoIdentity, rent: &Rent,
    registry_info: &AccountInfo<'_>, signer: &AccountInfo<'_>, correction: u64,
) -> ProgramResult {
    use crate::{accounts::{decode_state, validate_pda}, state::GuardianRegistry,
        guardian_clock_accounts::{GUARDIAN_REGISTRY_DISCRIMINATOR, GUARDIAN_REGISTRY_SEED}};
    if !signer.is_signer { return Err(ProgramError::MissingRequiredSignature); }
    if !signer.is_writable { return Err(error(Piv1Error::AccountNotWritable)); }
    if signer.owner != &system_program::ID || signer.executable || !signer.try_borrow_data()?.is_empty() {
        return Err(ProgramError::InvalidAccountData);
    }
    let remaining = (**signer.try_borrow_lamports()?).checked_sub(correction).ok_or(ProgramError::InsufficientFunds)?;
    if remaining < rent_floor(rent, 0).map_err(error)? { return Err(ProgramError::InsufficientFunds); }
    if registry_info.key != &config.guardian_registry { return Err(error(Piv1Error::InvalidAccountPda)); }
    validate_pda(program, registry_info.key, GUARDIAN_REGISTRY_SEED, config.bumps.guardian_registry).map_err(error)?;
    let registry: GuardianRegistry = decode_state(registry_info, program, rent, GuardianRegistry::SPACE,
        GUARDIAN_REGISTRY_DISCRIMINATOR).map_err(error)?;
    registry.validate().map_err(error)?;
    if registry.bump != config.bumps.guardian_registry || registry.revision != config.guardian_registry_revision {
        return Err(error(Piv1Error::InvalidGuardianSet));
    }
    // distinct() already excludes all supplied custody, mint and protocol addresses.
    let pool = protocol.pool();
    if registry.guardian_keys.contains(signer.key)
        || [*program, config.stake_program, config.htfp_recipient, config.team_owner_recipient,
            pool.manager(), pool.staker(), pool.stake_deposit_authority(), pool.lockup().custodian,
            protocol.manager_fee().owner, protocol.referrer().owner].contains(signer.key)
        || [protocol.manager_fee(), protocol.referrer()].iter().any(|a|
            a.delegate == Some(*signer.key).into() || a.close_authority == Some(*signer.key).into())
        || pool.preferred_deposit_validator_vote_address() == Some(*signer.key)
        || pool.preferred_withdraw_validator_vote_address() == Some(*signer.key)
        || pool.sol_withdraw_authority() == Some(*signer.key)
    {
        return Err(error(Piv1Error::AccountAlias));
    }
    Ok(())
}
