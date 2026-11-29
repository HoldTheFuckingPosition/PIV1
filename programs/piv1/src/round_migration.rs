//! Existing permissionless V1 to V2 round migration.
use anchor_lang::{prelude::{AccountInfo, Pubkey, Rent, SolanaSysvar}, solana_program::{
    entrypoint::ProgramResult, program::invoke_signed, program_error::ProgramError,
    system_instruction, system_program}};
use solana_sha256_hasher::hash;
use crate::{accounts::{authenticate_fixed_accounts, seeds, FixedAccountInfos},
    errors::Piv1Error, instruction_errors::{piv1_error_code, HOST_RUNTIME_UNAVAILABLE_CODE},
    state::DistributionLifecycle, state_persistence::StateEnvelope};
pub const MIGRATE_SELECTOR:[u8;8]=*b"PIV1MR02";
fn error(e:Piv1Error)->ProgramError{ProgramError::Custom(piv1_error_code(e))}
fn bad()->ProgramError{error(Piv1Error::ContributionObservationMismatch)}
fn add(a:u64,b:u64)->Result<u64,ProgramError>{a.checked_add(b).ok_or(error(Piv1Error::ArithmeticOverflow))}
fn sub(a:u64,b:u64)->Result<u64,ProgramError>{a.checked_sub(b).ok_or_else(bad)}
/// Permissionless, Idle-only, exact V1 -> V2 round extension. Existing Config,
/// completed summary, PDA and authorities are unchanged. Operational SOL pays
/// only the fresh rent shortfall; actual live use needs the deployment scope.
pub fn process_migration(program:&Pubkey,a:&[AccountInfo<'_>],data:&[u8])->ProgramResult{
    if data.len()!=9||data[..8]!=MIGRATE_SELECTOR||data[8]!=1{return Err(ProgramError::InvalidInstructionData);}
    if !cfg!(target_os="solana"){return Err(ProgramError::Custom(HOST_RUNTIME_UNAVAILABLE_CODE));}
    if a.len()!=10{return Err(ProgramError::NotEnoughAccountKeys);}
    let rent=Rent::get()?;let fixed=authenticate_fixed_accounts(program,&rent,roles(a)).map_err(error)?;
    let c=fixed.config();let r=fixed.distribution();c.ensure_unpaused().map_err(error)?;
    if r.version!=1||r.lifecycle!=DistributionLifecycle::Idle{return Err(error(Piv1Error::InvalidLifecycle));}
    if a[9].key!=&system_program::ID||!a[9].executable||a[9].is_writable{return Err(bad());}
    for (i,account) in a.iter().enumerate(){
        if account.is_signer || account.is_writable!=matches!(i,1|4){return Err(bad());}
    }
    let delta=rent.minimum_balance(crate::state::ActiveDistribution::SWAP_SPACE).saturating_sub(a[1].lamports());
    if fixed.operational_sol().economic_lamports().map_err(error)?<delta{return Err(error(Piv1Error::AccountRentDeficit));}
    let mut upgraded=*r;upgraded.version=crate::state::ActiveDistribution::SWAP_VERSION;
    let envelope=StateEnvelope::distribution(&upgraded).map_err(error)?;
    let mut expected=a.iter().map(|v|Record::read(v,None)).collect::<Result<Vec<_>,_>>()?;
    expected[4].lamports=sub(expected[4].lamports,delta)?;expected[1].lamports=add(expected[1].lamports,delta)?;
    if delta>0{
        let bump=[c.bumps.operational_sol_vault];let signer=[seeds::OPERATIONAL_SOL,bump.as_slice()];
        invoke_signed(&system_instruction::transfer(a[4].key,a[1].key,delta),&[a[4].clone(),a[1].clone(),a[9].clone()],&[&signer])?;
    }
    for (account,record)in a.iter().zip(&expected){if Record::read(account,Some(record))?!=*record{return Err(bad());}}
    #[allow(deprecated)]
    a[1].realloc(crate::state::ActiveDistribution::SWAP_SPACE,false)?;
    a[1].try_borrow_mut_data()?.copy_from_slice(envelope.as_bytes());
    expected[1].len=envelope.as_bytes().len();expected[1].hash=hash(envelope.as_bytes()).to_bytes();
    for(account,record)in a.iter().zip(&expected){if Record::read(account,Some(record))?!=*record{return Err(bad());}}
    anchor_lang::emit!(crate::events::DistributionRoundMigrated {round:*a[1].key,
        prior_version:1,new_version:2,rent_advanced_lamports:delta});
    Ok(())
}
fn roles<'a,'i>(a:&'a[AccountInfo<'i>])->FixedAccountInfos<'a,'i>{FixedAccountInfos{
    config:&a[0],active_distribution:&a[1],pending_sol:&a[2],principal_sol:&a[3],operational_sol:&a[4],
    distribution_escrow:&a[5],kif_sol:&a[6],principal_jito:&a[7],pending_jito:&a[8]}}

#[derive(Clone,Debug,PartialEq,Eq)]
struct Record{key:Pubkey,owner:Pubkey,signer:bool,writable:bool,executable:bool,rent_epoch:u64,lamports:u64,len:usize,hash:[u8;32]}
impl Record{
    fn read(a:&AccountInfo<'_>,known:Option<&Self>)->Result<Self,ProgramError>{
        let d=a.try_borrow_data()?;
        let readonly=known.filter(|r|cfg!(target_os="solana")&&!r.writable);
        Ok(Self{key:*a.key,owner:*a.owner,signer:a.is_signer,writable:a.is_writable,executable:a.executable,
            rent_epoch:a.rent_epoch,lamports:a.lamports(),len:d.len(),hash:readonly.map_or_else(||hash(&d).to_bytes(),|r|r.hash)})
    }
}
