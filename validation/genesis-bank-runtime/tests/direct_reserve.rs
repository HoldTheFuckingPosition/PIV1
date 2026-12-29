//! Fresh synthetic PIV1 V2 accounting and strict production ELF in Agave Bank.
//! Every tested operation is dispatched as an instruction with a verified local payer.
//! Real Stake Pool, Token and Stake executables enforce the nested PDA signatures.
use super::*;
use solana_keypair::Keypair;
use solana_message::{v0, AddressLookupTableAccount, VersionedMessage};
use solana_signer::Signer;
use solana_svm::transaction_commit_result::CommittedTransaction;
use solana_transaction::{versioned::VersionedTransaction, TransactionVerificationMode};

const GROSS: u64 = 2 * SOL;
const HISTORICAL: u64 = 19 * SOL;
const OPEN_HWM: u64 = HISTORICAL - GROSS;
const PRIOR_KIF: u64 = 1_234;
const OUTGOING: u64 = 1_610_000_000;
const LIMIT_SHORTFALL: u64 = 1_500_000_000;

pub(super) fn direct() -> Instruction {
    let mut a = base(&[0, 1, 2, 3, 5, 7, 10, 14, 16, 17]);
    for i in 2..9 {
        a.push(meta(target(i), false, false));
    }
    for id in [
        sysvar::clock::id(),
        withdraw(),
        sysvar::stake_history::id(),
        STAKE,
    ] {
        a.push(meta(id, false, false));
    }
    piv(b"PIV1RS01", &[], a)
}

pub(crate) fn signed_request(
    bank: &Bank,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    nonce: &mut u32,
    instructions: Vec<Instruction>,
) -> VersionedTransaction {
    let mut ixs = vec![
        ComputeBudgetInstruction::set_compute_unit_limit(LIMIT - *nonce),
        ComputeBudgetInstruction::request_heap_frame(HEAP),
        ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(8 * 1024 * 1024),
    ];
    *nonce += 1;
    // A shared manager/referrer appears once in the production ABI.
    let config = bank.get_account(&target(0)).unwrap();
    let shared =
        config.data()[22 + 8 * 32..22 + 9 * 32] == config.data()[22 + 9 * 32..22 + 10 * 32];
    for mut ix in instructions {
        if shared
            && ix.program_id == PROGRAM
            && ix
                .accounts
                .get(18)
                .is_some_and(|role| role.pubkey == key(204))
        {
            ix.accounts.remove(18);
        }
        ixs.push(ix);
    }
    let message = VersionedMessage::V0(
        v0::Message::try_compile(
            &payer.pubkey(),
            &ixs,
            std::slice::from_ref(alt),
            bank.last_blockhash(),
        )
        .unwrap(),
    );
    VersionedTransaction::try_new(message, &[payer]).unwrap()
}

pub(crate) fn step(
    bank: &Bank,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    nonce: &mut u32,
    name: &str,
    instructions: Vec<Instruction>,
) -> CommittedTransaction {
    let tx = signed_request(bank, payer, alt, nonce, instructions);
    let message_bytes = bincode::serialized_size(&tx.message).unwrap();
    let wire = bincode::serialized_size(&tx).unwrap();
    assert!(wire <= 1232);
    let signed = bank
        .verify_transaction(tx, TransactionVerificationMode::FullVerification)
        .unwrap();
    let batch = bank.prepare_sanitized_batch(std::slice::from_ref(&signed));
    let (mut results, _) = bank.load_execute_and_commit_transactions(
        &batch,
        ExecutionRecordingConfig::new_single_setting(true),
        &mut Default::default(),
        Some(256 * 1024),
    );
    let result = results.remove(0).unwrap();
    emit(
        json!({"kind":"reserve_step","case":name,"payer":payer.pubkey().to_string(),
        "wire_bytes":wire,"message_bytes":message_bytes,"fee":result.fee_details.total_fee(),
        "cu":result.executed_units,"status":format!("{:?}",result.status),
        "logs":result.log_messages}),
    );
    result
}

pub(super) fn seeded_world(
    a: &Keypair,
    b: &Keypair,
    shortfall: u64,
    empty: bool,
    fee_bps: u64,
) -> (World, GenesisConfig, AddressLookupTableAccount) {
    let (mut w, extras) = external_world();
    w.shared = shortfall != 1_000_000;
    let mut g = genesis(&w, extras);
    let floor = g.rent.minimum_balance(0);
    let initialized = w.state_bytes();
    for i in 0..16 {
        let mut data = match i {
            0..=8 => initialized[i].clone(),
            9..=13 => vec![],
            _ => w.token_bytes(),
        };
        let mut economic = 0;
        match i {
            0 => {
                let mut c = Config::read(&account(PROGRAM, 0, data));
                c.n[1] = OPEN_HWM;
                c.n[2] = HISTORICAL;
                c.n[5] = OUTGOING - shortfall;
                c.n[7] = PRIOR_KIF;
                c.n[13] = PRIOR_KIF;
                c.n[9] = OPEN_HWM;
                data = c.bytes();
                data[8] = 2;
                for role in 0..5 {
                    put64(&mut data, 934 + 8 * role, floor);
                }
            }
            1 => {
                data.resize(1199, 0);
                data[8] = 3;
            }
            3 => {
                // The prior earned guardian is active in the opening period.
                data[51] = 1;
                put64(&mut data, 60, PRIOR_KIF);
                put64(&mut data, 68, PRIOR_KIF);
            }
            9 => economic = OUTGOING - shortfall,
            13 => economic = PRIOR_KIF,
            14 => put64(&mut data, 64, HISTORICAL),
            _ => {}
        }
        let lamports = g.rent.minimum_balance(data.len()) + economic;
        g.accounts.insert(
            target(i),
            account(World::target_owner(i), lamports, data).into(),
        );
    }
    // Preserve total minted units and the economic backing across synthetic holders.
    put64(&mut g.accounts.get_mut(&key(221)).unwrap().data, 64, SOL);
    let pool = &mut g.accounts.get_mut(&JITO_POOL).unwrap().data;
    // SPL StakePool's None optional authorities select this Borsh layout.
    put64(pool, 402, 10_000);
    put64(pool, 410, fee_bps);
    let reserve = g.accounts.get_mut(&key(202)).unwrap();
    let delegated = if empty {
        reserve.lamports - STAKE_RENT
    } else {
        0
    };
    reserve.lamports -= delegated;
    if delegated > 0 {
        let stake = g.accounts.get_mut(&source(0)).unwrap();
        stake.lamports += delegated;
        put64(&mut stake.data, 156, 6 * SOL + delegated);
    }
    let list = g.accounts.get_mut(&key(201)).unwrap();
    put64(&mut list.data, 9, 6 * SOL + STAKE_RENT + delegated);
    list.data[1..5].copy_from_slice(&10_000_u32.to_le_bytes());
    list.data.resize(730009, 0);
    list.lamports = g.rent.minimum_balance(list.data.len());
    for payer in [a.pubkey(), b.pubkey()] {
        g.accounts.insert(
            payer,
            account(system_program::id(), 10 * SOL, vec![]).into(),
        );
    }
    let mut addresses: Vec<_> = direct()
        .accounts
        .into_iter()
        .chain(prepare().accounts)
        .chain(settle(&w).accounts)
        .chain(integrate().accounts)
        .map(|m| m.pubkey)
        .collect();
    addresses.sort();
    addresses.dedup();
    let alt = AddressLookupTableAccount {
        key: key(236),
        addresses,
    };
    let mut data = 1_u32.to_le_bytes().to_vec();
    append(&mut data, u64::MAX);
    append(&mut data, 0);
    data.resize(56, 0);
    for k in &alt.addresses {
        data.extend(k.as_ref());
    }
    g.accounts.insert(
        alt.key,
        account(
            solana_sdk_ids::address_lookup_table::id(),
            g.rent.minimum_balance(data.len()),
            data,
        )
        .into(),
    );
    (w, g, alt)
}

fn protected(bank: &Bank, w: &World) -> Vec<Option<AccountSharedData>> {
    (0..16)
        .map(target)
        .chain(w.recipients)
        .chain([JITO_POOL, JITO_MINT, key(201), key(202), key(203), key(204)])
        .map(|k| bank.get_account(&k))
        .collect()
}

fn require_refusal(
    bank: &Bank,
    w: &World,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    nonce: &mut u32,
    name: &str,
    ix: Instruction,
) -> InstructionError {
    let before = protected(bank, w);
    let result = step(bank, payer, alt, nonce, name, vec![ix]);
    assert_eq!(
        protected(bank, w),
        before,
        "{name}: compare all economic/cadence/recipient accounts"
    );
    match result.status {
        Err(TransactionError::InstructionError(3, error @ InstructionError::Custom(_))) => error,
        Err(TransactionError::InstructionError(3, InstructionError::InvalidInstructionData))
            if name == "retired_dex_selector" =>
        {
            InstructionError::InvalidInstructionData
        }
        other => panic!("{name}: expected refusal in PIV1, got {other:?}"),
    }
}

fn funded_cycle(
    bank: &Bank,
    w: &World,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    nonce: &mut u32,
    expected_shortfall: u64,
    pending: u64,
    fee_bps: u64,
) {
    let get = |key: &Pubkey| bank.get_account(key).unwrap();
    let reserve_before = get(&key(202)).lamports();
    let escrow_before = get(&target(12)).lamports();
    let manager_before = units(&get(&key(203)));
    let mint_before = u64at(get(&JITO_MINT).data(), 36);
    let (pool_before, supply_before, _) = pool_ratio(&get(&JITO_POOL));
    let custody_before = units(&get(&target(14)));
    let opening = Config::read(&get(&target(0)));
    let result = step(bank, payer, alt, nonce, "reserve_withdraw", vec![direct()]);
    assert_eq!(result.status, Ok(()));
    let spent = custody_before - units(&get(&target(14)));
    let book = value(custody_before, pool_before, supply_before)
        - value(custody_before - spent, pool_before, supply_before);
    let next_unit_debit = value(custody_before, pool_before, supply_before)
        - value(custody_before - spent - 1, pool_before, supply_before);
    assert!(book <= expected_shortfall && next_unit_debit > expected_shortfall);
    let fee_units = units(&get(&key(203))) - manager_before;
    let burned = mint_before - u64at(get(&JITO_MINT).data(), 36);
    assert_eq!(fee_units, (spent * fee_bps).div_ceil(10_000));
    assert_eq!(fee_units + burned, spent);
    let actual = reserve_before - get(&key(202)).lamports();
    assert_eq!(actual, value(burned, pool_before, supply_before));
    assert!(actual > 0 && actual <= book);
    assert!((book - actual) * 10_000 <= book * cost_cap());
    assert!(
        value(custody_before - spent, pool_before, supply_before)
            >= opening.n[1] + pending + value(GROSS, 1950, 10_000)
    );
    assert_eq!(
        get(&target(12)).lamports() - escrow_before,
        pending + actual
    );
    assert_eq!(get(&target(1)).data()[11], 2);
    // Both inner Stake and Token successes require the correct runtime signer seeds.
    assert!(result
        .log_messages
        .as_ref()
        .unwrap()
        .iter()
        .any(|l| l == "Program log: Instruction: WithdrawSolWithSlippage"));
    for id in [JITO_PROGRAM, STAKE, TOKEN] {
        assert!(result
            .log_messages
            .as_ref()
            .unwrap()
            .contains(&format!("Program {id} success")));
    }
    // PIV1's authority appeared as a readonly nonsigner in the actual outer instruction.
    assert!(
        !direct()
            .accounts
            .iter()
            .find(|m| m.pubkey == authority())
            .unwrap()
            .is_signer
    );
    require_refusal(bank, w, payer, alt, nonce, "repeat_prepare", direct());
    let beneficiaries = w.recipients.map(|k| get(&k).lamports());
    let net = pending + actual;
    let h = value(net, 5900, 8050);
    let team = value(net, 1950, 8050);
    let kif = value(net, 200, 8050);
    let old_kif = get(&target(13)).lamports();
    let settlement = step(bank, payer, alt, nonce, "settlement", vec![settle(w)]);
    assert_eq!(settlement.status, Ok(()));
    assert_eq!(get(&w.recipients[0]).lamports() - beneficiaries[0], h);
    assert_eq!(get(&w.recipients[1]).lamports() - beneficiaries[1], team);
    assert_eq!(get(&target(13)).lamports() - old_kif, kif);
    assert_eq!(u64at(get(&target(3)).data(), 60), PRIOR_KIF + kif);
    assert_eq!(u64at(get(&target(3)).data(), 68), PRIOR_KIF + kif);
    let settled = Config::read(&get(&target(0)));
    let compound = value(GROSS, 1950, 10_000);
    assert_eq!(
        settled.n[1],
        opening.n[1] + compound + expected_shortfall - book + net - h - team - kif
    );
    assert_eq!(settled.n[7], PRIOR_KIF + kif);
    assert_eq!(settled.n[8], 0);
    require_refusal(bank, w, payer, alt, nonce, "repeat_settlement", settle(w));
    let integration = step(bank, payer, alt, nonce, "integration", vec![integrate()]);
    assert_eq!(integration.status, Ok(()));
    let final_config = Config::read(&get(&target(0)));
    assert_eq!(final_config.n[1], settled.n[1] + pending);
    assert_eq!(final_config.n[2], HISTORICAL - spent);
    assert_eq!(final_config.n[5], 0);
    assert_eq!(final_config.n[9], opening.n[9] + pending);
    assert_eq!(final_config.n[7], PRIOR_KIF + kif);
    assert_eq!(get(&target(1)).data()[11], 0);
    require_refusal(
        bank,
        w,
        payer,
        alt,
        nonce,
        "repeat_after_completion",
        direct(),
    );
    emit(
        json!({"kind":"reserve_cycle","shortfall":expected_shortfall,"spent_units":spent,
        "nominal_bps":fee_bps,"cap_bps":cost_cap(),"fee_units":fee_units,"book":book,"actual_credit":actual,"cost_lamports":book-actual,
        "prepare_cu":result.executed_units,"settlement_cu":settlement.executed_units,
        "integration_cu":integration.executed_units,"total_cu":result.executed_units+settlement.executed_units+integration.executed_units,
        "hwm":final_config.n[1],"full_contribution":pending,"kif_after":final_config.n[7]}),
    );
}

fn cost_cap() -> u64 {
    match env::var("PIV1_BANK_PROFILE").as_deref() {
        Ok("release") => 100,
        Ok("december" | "november") => 15,
        Err(_) if !cfg!(feature = "strict-reserve-sbpfv3") => 15,
        _ => panic!("missing direct reserve test profile"),
    }
}

#[test]
fn reserve_route_and_settlement() {
    // Independent Banks cover endpoint selection, waiting, retry and refused inputs.
    for (case, shortfall, empty, fee_bps) in [
        ("zero", 0, false, 8),
        ("small", 1_000_000, false, 8),
        ("observed_ratio", 4_113, false, 10),
        ("upper", LIMIT_SHORTFALL - 1, false, 8),
        ("at_threshold", LIMIT_SHORTFALL, false, 8),
        ("refill_retry", 50_000_000, true, 8),
        ("wait_deposit_retry", 50_000_000, true, 8),
        ("wait_until_delayed", LIMIT_SHORTFALL - 1, true, 8),
        ("fee_limit", 50_000_000, true, 250),
        ("nominal_exact", 10_000, false, cost_cap()),
        ("nominal_above", 10_000, false, cost_cap() + 1),
        ("zero_fee_fraction", 10_000, false, 0),
        ("zero_fee_disabled", 10_000, false, 0),
        ("invalid_denominator", 10_000, false, 1),
        ("fee_over_unity", 10_000, false, 10_001),
        ("stale", 50_000_000, true, 8),
        ("wrong_reserve", 50_000_000, true, 8),
        ("unbacked_principal", 50_000_000, true, 8),
    ] {
        let first = Keypair::new();
        let second = Keypair::new();
        let (w, mut g, alt) = seeded_world(&first, &second, shortfall, empty, fee_bps);
        if matches!(case, "zero_fee_disabled" | "invalid_denominator") {
            put64(&mut g.accounts.get_mut(&JITO_POOL).unwrap().data, 402, 0);
        }
        if case == "observed_ratio" {
            // Retained Testnet mark and fee; all Bank balances and activity are local.
            let (total, supply) = (4_475_028_630_821, 3_335_403_244_837);
            let pool = &mut g.accounts.get_mut(&JITO_POOL).unwrap().data;
            put64(pool, 258, total);
            put64(pool, 266, supply);
            put64(
                &mut g.accounts.get_mut(&JITO_MINT).unwrap().data,
                36,
                supply,
            );
            put64(
                &mut g.accounts.get_mut(&key(203)).unwrap().data,
                64,
                supply - 20 * SOL,
            );
            g.accounts.get_mut(&key(202)).unwrap().lamports += total - 1_000 * SOL;
            let mut c = Config::read(&AccountSharedData::from(g.accounts[&target(0)].clone()));
            c.n[1] = value(HISTORICAL, total, supply) - GROSS;
            c.n[9] = c.n[1];
            g.accounts.get_mut(&target(0)).unwrap().data = c.bytes();
        }
        if case == "unbacked_principal" {
            // Off-ledger missing token unit, with the total mint supply untouched.
            put64(
                &mut g.accounts.get_mut(&target(14)).unwrap().data,
                64,
                HISTORICAL - 1,
            );
            put64(
                &mut g.accounts.get_mut(&key(221)).unwrap().data,
                64,
                SOL + 1,
            );
        }
        let directory = Path::new(&env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap()).join(case);
        fs::create_dir_all(&directory).unwrap();
        let leader = SlotLeader {
            id: key(246),
            vote_address: key(247),
        };
        let root =
            Bank::new_with_paths_for_tests(&g, Some(bounded()), vec![directory], Some(leader));
        let (root, forks) = root.wrap_with_bank_forks_for_tests();
        let bank = Bank::new_from_parent_with_bank_forks(&forks, root, leader, 1);
        let mut clock = bank.clock();
        clock.unix_timestamp = 1_000_000;
        bank.set_sysvar_for_tests(&clock);
        let mut nonce = 0;
        if case == "small" {
            let mut retired = direct();
            retired.data = b"PIV1JS01\x01".to_vec();
            assert_eq!(
                require_refusal(
                    &bank,
                    &w,
                    &first,
                    &alt,
                    &mut nonce,
                    "retired_dex_selector",
                    retired
                ),
                InstructionError::InvalidInstructionData
            );
        }
        match case {
            "zero" => {
                require_refusal(
                    &bank,
                    &w,
                    &first,
                    &alt,
                    &mut nonce,
                    "direct_rejects_zero",
                    direct(),
                );
                let r = step(
                    &bank,
                    &first,
                    &alt,
                    &mut nonce,
                    "zero_liquid",
                    vec![cycle_prepare()],
                );
                assert_eq!(r.status, Ok(()));
                assert_eq!(bank.get_account(&target(1)).unwrap().data()[11], 2);
                assert_eq!(units(&bank.get_account(&target(14)).unwrap()), HISTORICAL);
            }
            "at_threshold" => {
                require_refusal(
                    &bank,
                    &w,
                    &first,
                    &alt,
                    &mut nonce,
                    "direct_rejects_equality",
                    direct(),
                );
                let unfunded = require_refusal(
                    &bank,
                    &w,
                    &first,
                    &alt,
                    &mut nonce,
                    "delayed_requires_operating_rent",
                    prepare(),
                );
                assert_eq!(unfunded, InstructionError::Custom(6020));
                let rent = solana_system_interface::instruction::transfer(
                    &first.pubkey(),
                    &target(11),
                    10_000_000,
                );
                assert_eq!(
                    step(
                        &bank,
                        &first,
                        &alt,
                        &mut nonce,
                        "fund_delayed_leg_rents",
                        vec![rent]
                    )
                    .status,
                    Ok(())
                );
                let r = step(
                    &bank,
                    &first,
                    &alt,
                    &mut nonce,
                    "equality_delayed",
                    vec![prepare()],
                );
                assert_eq!(r.status, Ok(()));
                assert_eq!(bank.get_account(&target(1)).unwrap().data()[11], 1);
            }
            "refill_retry" | "wait_deposit_retry" | "wait_until_delayed" => {
                let unavailable = require_refusal(
                    &bank,
                    &w,
                    &first,
                    &alt,
                    &mut nonce,
                    "reserve_unavailable",
                    direct(),
                );
                assert_eq!(unavailable, InstructionError::Custom(6076));
                assert_eq!(bank.get_account(&target(1)).unwrap().data()[11], 0);
                let replenish = solana_system_interface::instruction::transfer(
                    &second.pubkey(),
                    &key(202),
                    SOL,
                );
                if case == "refill_retry" {
                    let refill = step(
                        &bank,
                        &second,
                        &alt,
                        &mut nonce,
                        "reserve_refill",
                        vec![replenish],
                    );
                    assert_eq!(refill.status, Ok(()));
                    funded_cycle(
                        &bank,
                        &w,
                        &second,
                        &alt,
                        &mut nonce,
                        shortfall,
                        OUTGOING - shortfall,
                        fee_bps,
                    );
                } else if case == "wait_deposit_retry" {
                    let contribution = 10_000_000;
                    let mut deposit = deposit_sol(contribution);
                    deposit.accounts[4].pubkey = second.pubkey();
                    let r = step(
                        &bank,
                        &second,
                        &alt,
                        &mut nonce,
                        "deposit_and_replenish_reserve",
                        vec![deposit, replenish],
                    );
                    assert_eq!(r.status, Ok(()));
                    funded_cycle(
                        &bank,
                        &w,
                        &second,
                        &alt,
                        &mut nonce,
                        shortfall - contribution,
                        OUTGOING - shortfall + contribution,
                        fee_bps,
                    );
                } else {
                    clock.unix_timestamp += 10 * 86_400;
                    bank.set_sysvar_for_tests(&clock);
                    let r = step(
                        &bank,
                        &second,
                        &alt,
                        &mut nonce,
                        "pool_recognizes_growth_while_idle",
                        vec![
                            replenish,
                            update_pool(),
                            solana_system_interface::instruction::transfer(
                                &second.pubkey(),
                                &target(11),
                                10_000_000,
                            ),
                        ],
                    );
                    assert_eq!(r.status, Ok(()));
                    let (total, supply, _) = pool_ratio(&bank.get_account(&JITO_POOL).unwrap());
                    let gross = value(HISTORICAL, total, supply) - OPEN_HWM;
                    let now = value(gross, 5900, 10000)
                        + value(gross, 1950, 10000)
                        + value(gross, 200, 10000)
                        - (OUTGOING - shortfall);
                    assert!(gross > GROSS && now > LIMIT_SHORTFALL);
                    let route_error = require_refusal(
                        &bank,
                        &w,
                        &second,
                        &alt,
                        &mut nonce,
                        "wait_outgrows_direct",
                        direct(),
                    );
                    assert_ne!(unavailable, route_error);
                    let r = step(
                        &bank,
                        &second,
                        &alt,
                        &mut nonce,
                        "wait_admits_delayed",
                        vec![prepare()],
                    );
                    assert_eq!(r.status, Ok(()));
                    assert_eq!(bank.get_account(&target(1)).unwrap().data()[11], 1);
                }
            }
            "nominal_above" | "invalid_denominator" | "fee_over_unity" => {
                let error = require_refusal(&bank, &w, &first, &alt, &mut nonce, case, direct());
                assert_eq!(
                    error,
                    InstructionError::Custom(if case == "nominal_above" { 6077 } else { 6114 })
                );
            }
            "wrong_reserve" | "unbacked_principal" => {
                let mut ix = direct();
                if case == "wrong_reserve" {
                    ix.accounts[16].pubkey = source(0);
                }
                let error = require_refusal(&bank, &w, &first, &alt, &mut nonce, case, ix);
                assert_ne!(error, InstructionError::Custom(6076));
            }
            "fee_limit" | "stale" => {
                if case == "stale" {
                    clock.epoch += 1;
                    bank.set_sysvar_for_tests(&clock);
                }
                let rejected = require_refusal(&bank, &w, &first, &alt, &mut nonce, case, direct());
                assert_eq!(
                    rejected,
                    InstructionError::Custom(if case == "fee_limit" { 6077 } else { 6046 })
                );
                // Refill only the reserve. Invalid data must still refuse with the same cause.
                let r = step(
                    &bank,
                    &first,
                    &alt,
                    &mut nonce,
                    "refill_with_invalid_pool",
                    vec![solana_system_interface::instruction::transfer(
                        &first.pubkey(),
                        &key(202),
                        SOL,
                    )],
                );
                assert_eq!(r.status, Ok(()));
                assert_eq!(
                    require_refusal(
                        &bank,
                        &w,
                        &second,
                        &alt,
                        &mut nonce,
                        "invalid_funded",
                        direct()
                    ),
                    rejected
                );
            }
            _ => funded_cycle(
                &bank,
                &w,
                &first,
                &alt,
                &mut nonce,
                shortfall,
                OUTGOING - shortfall,
                fee_bps,
            ),
        }
    }
}

// Replay an actual November RS01 receipt under the candidate, independently
// of the Loader rehearsal. The pool's new fee is deliberately inadmissible.
#[cfg(feature = "strict-reserve-sbpfv3")]
#[test]
fn settles_frozen_direct() {
    use crate::grant_recovery::local_bank;
    const GAP: u64 = 10_000;
    const OUTPUT: u64 = 9_985;
    let payer = Keypair::new();
    let other = Keypair::new();
    let (w, mut g, alt) = seeded_world(&payer, &other, GAP, false, 15);
    assert_eq!(
        env::var("PIV_LIFECYCLE_LEGACY_SHA256").unwrap(),
        "aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279"
    );
    loader(&mut g, "LEGACY", PROGRAM, Some(w.vault));
    let (old, _forks) = local_bank(&g, "frozen-before");
    let mut nonce = 0;
    let prepared = step(
        &old,
        &payer,
        &alt,
        &mut nonce,
        "frozen_RS01",
        vec![direct()],
    );
    assert_eq!(prepared.status, Ok(()));
    let receipt = old.get_account(&target(1)).unwrap();
    assert_eq!(receipt.data()[11], 2);
    assert_eq!(receipt.data()[803], 1);
    assert_eq!(
        [0, 1, 2, 3].map(|i| u64at(receipt.data(), 804 + i * 8)),
        [GAP, GAP, OUTPUT, OUTPUT]
    );
    for id in (0..16)
        .map(target)
        .chain([payer.pubkey(), JITO_POOL, JITO_MINT, key(202), key(203)])
    {
        g.accounts.insert(id, old.get_account(&id).unwrap().into());
    }
    put64(&mut g.accounts.get_mut(&JITO_POOL).unwrap().data, 410, 250);
    loader(&mut g, "PIV", PROGRAM, Some(w.vault));
    let (bank, _forks) = local_bank(&g, "frozen-after");
    let get = |k| bank.get_account(&k).unwrap();
    assert_eq!(get(target(1)), receipt);
    let prior = w.recipients.map(|k| get(k).lamports());
    let cash = OUTGOING - GAP + OUTPUT;
    assert_eq!(get(target(12)).lamports(), g.rent.minimum_balance(0) + cash);
    let [h, team, kif] = [5900, 1950, 200].map(|bps| value(cash, bps, 8050));
    let settled = step(
        &bank,
        &payer,
        &alt,
        &mut nonce,
        "frozen_SD01",
        vec![settle(&w)],
    );
    assert_eq!(settled.status, Ok(()));
    assert_eq!(
        w.recipients.map(|k| get(k).lamports()),
        [prior[0] + h, prior[1] + team]
    );
    let integrated = step(
        &bank,
        &payer,
        &alt,
        &mut nonce,
        "frozen_IP01",
        vec![integrate()],
    );
    assert_eq!(integrated.status, Ok(()));
    let c = Config::read(&get(target(0)));
    assert_eq!(
        c.n[1],
        OPEN_HWM + value(GROSS, 1950, 10_000) + cash - h - team - kif + OUTGOING - GAP
    );
    assert_eq!(c.n[7], PRIOR_KIF + kif);
    assert_eq!(c.n[9], OPEN_HWM + OUTGOING - GAP);
    assert_eq!(get(target(1)).data()[11], 0);
    emit(
        json!({"kind":"frozen_direct","frozen_fee_bps":15,"current_fee_bps":250,
        "debit":GAP,"received":OUTPUT,"htfp":h,"team":team,"kif":kif,"hwm":c.n[1],"idle":true}),
    );
}

#[test]
fn settles_preexisting_dex_receipts() {
    const SPENT: u64 = 1_000_000;
    const OUTPUT: u64 = 960_000;
    const MINIMUM: u64 = 950_000;
    const PENDING: u64 = OUTGOING - SPENT;
    const CASH: u64 = PENDING + OUTPUT;
    let compound = value(GROSS, 1950, 10_000);
    for (version, size) in [(2, 924), (3, 1199)] {
        let a = Keypair::new();
        let b = Keypair::new();
        let (w, mut g, alt) = seeded_world(&a, &b, SPENT, false, 8);
        // An independently encoded prior round. Its old 95% floor admits its
        // 96% proceeds, below the prototype floor. No market or router is loaded.
        let mut c = Config::read(&AccountSharedData::from(g.accounts[&target(0)].clone()));
        c.prepared = Some(1_000_000);
        c.n[0] = 1;
        g.accounts.get_mut(&target(0)).unwrap().data = c.bytes();
        let mut r = w.state_bytes()[1][..14].to_vec();
        r[8] = version;
        r[11] = 2;
        append(&mut r, 0);
        r.push(0); // sequence 0, no completed summary
        for n in [
            1_000_000,
            1,
            0,
            OPEN_HWM,
            HISTORICAL,
            0,
            HISTORICAL,
            1_000 * SOL,
            1_000 * SOL,
            0,
            1,
            GROSS,
            0,
            value(GROSS, 5900, 10000),
            compound,
            value(GROSS, 1950, 10000),
            value(GROSS, 200, 10000),
            0,
            OUTGOING,
            PENDING,
            PENDING,
            0,
            0,
            0,
            0,
            0,
            OPEN_HWM + compound,
        ] {
            append(&mut r, n);
        }
        r.extend(1_u16.to_le_bytes());
        r.extend([0; 14 * 8]);
        append(&mut r, CASH);
        append(&mut r, OUTGOING);
        for k in [w.recipients[0], w.recipients[1], target(2)] {
            r.extend(k.as_ref());
        }
        append(&mut r, 0);
        for i in 0..6 {
            r.extend(key(96 - i).as_ref());
        }
        r.extend([1, 1]);
        append(&mut r, 0);
        append(&mut r, 0);
        append(&mut r, compound);
        append(&mut r, OPEN_HWM + compound);
        r.extend([0; 13 * 8]);
        assert_eq!(r.len(), 803);
        r.push(1);
        for n in [SPENT, SPENT, OUTPUT, MINIMUM] {
            append(&mut r, n);
        }
        r.resize(size, 0);
        g.accounts.get_mut(&target(1)).unwrap().data = r;
        g.accounts.get_mut(&target(1)).unwrap().lamports = g.rent.minimum_balance(size);
        g.accounts.get_mut(&target(9)).unwrap().lamports -= PENDING;
        g.accounts.get_mut(&target(12)).unwrap().lamports += CASH;
        put64(
            &mut g.accounts.get_mut(&target(14)).unwrap().data,
            64,
            HISTORICAL - SPENT,
        );
        put64(
            &mut g.accounts.get_mut(&key(221)).unwrap().data,
            64,
            SOL + SPENT,
        );
        let directory = Path::new(&env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap())
            .join(format!("legacy-{version}"));
        fs::create_dir_all(&directory).unwrap();
        let leader = SlotLeader {
            id: key(246),
            vote_address: key(247),
        };
        let root =
            Bank::new_with_paths_for_tests(&g, Some(bounded()), vec![directory], Some(leader));
        let (root, forks) = root.wrap_with_bank_forks_for_tests();
        let bank = Bank::new_from_parent_with_bank_forks(&forks, root, leader, 1);
        let mut clock = bank.clock();
        clock.unix_timestamp = 1_000_001;
        bank.set_sysvar_for_tests(&clock);
        let mut nonce = 0;
        let get = |k: &Pubkey| bank.get_account(k).unwrap();
        let recipients = w.recipients.map(|k| get(&k).lamports());
        let h = value(CASH, 5900, 8050);
        let t = value(CASH, 1950, 8050);
        let kif = value(CASH, 200, 8050);
        let s = step(
            &bank,
            &a,
            &alt,
            &mut nonce,
            "settle_legacy_dex",
            vec![settle(&w)],
        );
        assert_eq!(s.status, Ok(()));
        assert_eq!(get(&w.recipients[0]).lamports(), recipients[0] + h);
        assert_eq!(get(&w.recipients[1]).lamports(), recipients[1] + t);
        let i = step(
            &bank,
            &b,
            &alt,
            &mut nonce,
            "integrate_legacy_dex",
            vec![integrate()],
        );
        assert_eq!(i.status, Ok(()));
        let c = Config::read(&get(&target(0)));
        assert_eq!(c.n[1], OPEN_HWM + compound + CASH - h - t - kif + PENDING);
        assert_eq!(c.n[7], PRIOR_KIF + kif);
        assert_eq!(c.n[9], OPEN_HWM + PENDING);
        let r = get(&target(1));
        assert_eq!(r.data()[8], version);
        assert_eq!(r.data()[11], 0);
    }
}

#[cfg(feature = "strict-reserve-sbpfv3")]
#[path = "grant_delayed.rs"]
mod grant_delayed;

#[cfg(feature = "strict-reserve-sbpfv3")]
#[path = "rounding.rs"]
pub(super) mod rounding;

#[cfg(feature = "strict-reserve-sbpfv3")]
#[path = "testnet_copy.rs"]
mod testnet_copy;

#[cfg(feature = "strict-reserve-sbpfv3")]
#[path = "readiness_routes.rs"]
mod readiness;

#[cfg(feature = "strict-reserve-sbpfv3")]
#[test]
fn readiness_routes() {
    readiness::compare_dispatch();
}
