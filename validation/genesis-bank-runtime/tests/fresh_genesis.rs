//! Candidate-only initialization. The historical branch uses the archive's
//! real initializer, then moves its accounts into a separate candidate Bank.
use super::*;
use grant_recovery::{approve_action, local_bank, send, send_checked, table, Members};
use solana_keypair::Keypair;
use solana_message::AddressLookupTableAccount;
use solana_signer::Signer;
use solana_system_interface::instruction::transfer;

const EXECUTE_FEE: u64 = 10_000; // Two signatures in this local fee schedule.
const SIZES: [usize; 16] = [
    1014, 1199, 210, 84, 84, 84, 84, 84, 84, 0, 0, 0, 0, 0, 165, 165,
];

fn initializer(w: &World) -> Instruction {
    Instruction {
        program_id: PROGRAM,
        accounts: w
            .roles
            .iter()
            .map(|r| meta(r.key, r.writable, r.signer))
            .collect(),
        data: w.inner_data.clone(),
    }
}

fn targets(bank: &Bank, w: &World) -> [AccountSharedData; 16] {
    std::array::from_fn(|i| bank.get_account(&w.roles[7 + i].key).unwrap())
}

fn assert_idle(round: &AccountSharedData, version: u8, size: usize) {
    assert_eq!(round.owner(), &PROGRAM);
    assert_eq!(round.data().len(), size);
    assert_eq!(
        &round.data()[..11],
        &[
            104,
            51,
            125,
            187,
            226,
            55,
            209,
            99,
            version,
            World::derive(1).1,
            1
        ]
    );
    // Idle, sequence zero, no receipts or summaries and canonical padding.
    assert!(round.data()[11..].iter().all(|&b| b == 0));
}

fn next_proposal(bank: &Bank, w: &mut World) {
    let ms = w.roles[2].key;
    let index = u64at(bank.get_account(&ms).unwrap().data(), 78) + 1;
    let seeds = [
        b"multisig".as_slice(),
        ms.as_ref(),
        b"transaction",
        &index.to_le_bytes(),
    ];
    w.roles[4].key = Pubkey::find_program_address(&seeds, &SQUADS).0;
    w.roles[3].key = Pubkey::find_program_address(
        &[seeds[0], seeds[1], seeds[2], seeds[3], b"proposal"],
        &SQUADS,
    )
    .0;
}

fn migrate(
    bank: &Bank,
    w: &mut World,
    members: &Members,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    nonce: &mut u32,
) -> [AccountSharedData; 16] {
    let rent = &bank.rent_collector().rent;
    let original = targets(bank, w);
    assert_idle(&original[1], 1, 891);
    let operational = rent.minimum_balance(924) - rent.minimum_balance(891);
    let external = rent.minimum_balance(1199) - rent.minimum_balance(924);
    send(
        bank,
        payer,
        None,
        alt,
        transfer(&payer.pubkey(), &target(11), operational),
        "fund-operational",
        nonce,
    );
    let mut fixed = base(&[1, 4]);
    fixed.truncate(9);
    fixed.push(meta(system_program::id(), false, false));
    let mr02 = send(
        bank,
        payer,
        None,
        alt,
        piv(b"PIV1MR02", &[], fixed),
        "permissionless-MR02",
        nonce,
    );
    let after = targets(bank, w);
    assert_idle(&after[1], 2, 924);
    assert_eq!(after[1].lamports(), rent.minimum_balance(924));
    for i in (0..16).filter(|i| *i != 1) {
        assert_eq!(after[i], original[i]);
    }

    next_proposal(bank, w);
    let mut accounts = w.roles[..7]
        .iter()
        .map(|r| meta(r.key, false, r.signer))
        .collect::<Vec<_>>();
    for i in [0, 2, 3, 4, 5, 6, 7, 8] {
        accounts.push(meta(w.roles[7 + i].key, false, false));
    }
    accounts.push(meta(sysvar::clock::id(), false, false));
    for i in [1, 9, 10, 11, 12, 13, 14, 15] {
        accounts.push(meta(target(i), i == 1, false));
    }
    accounts.extend([
        meta(system_program::id(), false, false),
        meta(payer.pubkey(), true, true),
    ]);
    let mut args = vec![7]; // Vault index of this local Squads multisig.
    args.extend(Sha256::digest(after[1].data()));
    append(&mut args, external);
    let action = approve_action(
        bank,
        w,
        members,
        payer,
        alt,
        piv(b"PIV1MR03", &args, accounts),
        nonce,
    );
    let balance = bank.get_balance(&payer.pubkey());
    let mr03 = send(
        bank,
        payer,
        Some(&members.keys[0]),
        alt,
        action,
        "execute",
        nonce,
    );
    assert_eq!(bank.get_account(&w.roles[3].key).unwrap().data()[48], 5);
    assert_eq!(
        balance - bank.get_balance(&payer.pubkey()),
        external + EXECUTE_FEE
    );
    let migrated = targets(bank, w);
    assert_idle(&migrated[1], 3, 1199);
    assert_eq!(migrated[1].lamports(), rent.minimum_balance(1199));
    for i in (0..16).filter(|i| *i != 1) {
        assert_eq!(migrated[i], original[i]);
    }
    emit(
        json!({"kind":"legacy_migration","mr02_cu":mr02,"operational_rent":operational,
        "mr03_cu":mr03,"external_rent":external,"confirmed_votes":4}),
    );
    migrated
}

fn funded_genesis(
    members: &Members,
    payer: &Keypair,
    rent_payer: &Keypair,
    htfp: Option<Pubkey>,
) -> (World, GenesisConfig) {
    let (mut w, extras) = external_world();
    if let Some(reserve) = htfp {
        // Bind both the read-only witness and the destination encoded in IN02
        // before any action is proposed. The second fixture beneficiary stays separate.
        let original = w.recipients[0];
        let offset = 11 + 7 * 32; // Native header and seven protocol addresses.
        let recipient = &mut w.inner_data[offset..offset + 32];
        assert_eq!(recipient, original.as_ref());
        recipient.copy_from_slice(reserve.as_ref());
        w.roles.iter_mut().find(|r| r.key == original).unwrap().key = reserve;
        w.recipients[0] = reserve;
    }
    for (i, (reward, _)) in members.rewards.iter().enumerate() {
        w.roles[10 + i].key = *reward;
    }
    w.roles[w.payer].key = rent_payer.pubkey();
    let mut g = genesis(&w, extras);
    members.multisig(&w, &mut g);
    for signer in &members.keys {
        g.accounts.insert(
            signer.pubkey(),
            account(system_program::id(), SOL, vec![]).into(),
        );
    }
    g.accounts.insert(
        payer.pubkey(),
        account(system_program::id(), 10 * SOL, vec![]).into(),
    );
    (w, g)
}

fn install(
    legacy: bool,
    members: &Members,
    payer: &Keypair,
    rent_payer: &Keypair,
) -> [AccountSharedData; 16] {
    let (mut w, mut g) = funded_genesis(members, payer, rent_payer, None);
    let mut sizes = SIZES;
    let label = if legacy {
        assert_eq!(
            env::var("PIV_LIFECYCLE_LEGACY_SHA256").unwrap(),
            "aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279"
        );
        loader(&mut g, "LEGACY", PROGRAM, Some(w.vault));
        sizes[1] = 891;
        "archived-genesis"
    } else {
        "candidate-genesis"
    };
    let floor = g.rent.minimum_balance(0);
    let budget: u64 = sizes.iter().map(|&size| g.rent.minimum_balance(size)).sum();
    let short = budget + EXECUTE_FEE + floor - 1;
    g.accounts.get_mut(&rent_payer.pubkey()).unwrap().lamports = short;
    let alt = table(&mut g, w.roles.iter().map(|r| r.key).collect());
    let (bank, _forks) = local_bank(&g, label);
    let mut nonce = 0;
    let action = approve_action(&bank, &w, members, payer, &alt, initializer(&w), &mut nonce);
    let proposal = bank.get_account(&w.roles[3].key).unwrap();
    let absent = || {
        for r in &w.roles[7..23] {
            assert!(bank.get_account(&r.key).is_none());
        }
    };
    absent();
    send_checked(
        &bank,
        rent_payer,
        Some(&members.keys[0]),
        &alt,
        action.clone(),
        "rent-one-short",
        &mut nonce,
        Some(6123),
    );
    absent();
    assert_eq!(bank.get_account(&w.roles[3].key).unwrap(), proposal);
    assert_eq!(bank.get_balance(&rent_payer.pubkey()), short - EXECUTE_FEE);
    send(
        &bank,
        payer,
        None,
        &alt,
        transfer(&payer.pubkey(), &rent_payer.pubkey(), EXECUTE_FEE + 1),
        "fund-rent-retry",
        &mut nonce,
    );
    let cu = send(
        &bank,
        rent_payer,
        Some(&members.keys[0]),
        &alt,
        action,
        "execute",
        &mut nonce,
    );
    assert_eq!(bank.get_account(&w.roles[3].key).unwrap().data()[48], 5);
    assert_eq!(bank.get_balance(&rent_payer.pubkey()), floor);
    let initial = targets(&bank, &w);
    for (i, a) in initial.iter().enumerate() {
        assert_eq!(a.owner(), &World::target_owner(i));
        assert_eq!(a.data().len(), sizes[i]);
        assert_eq!(
            a.lamports(),
            bank.rent_collector().rent.minimum_balance(sizes[i])
        );
        if i >= 14 {
            assert_eq!(a.data(), w.token_bytes());
        }
    }
    let cfg = Config::read(&initial[0]);
    assert_eq!(&cfg.prefix[8..11], &[2, 1, 0]);
    assert_eq!(cfg.prefix[11], World::derive(0).1);
    assert_eq!(cfg.prefix[13], World::derive(1).1);
    assert_eq!(cfg.n, [0; 19]);
    assert_eq!((cfg.prepared, cfg.insufficient), (None, None));
    for i in 0..5 {
        assert_eq!(u64at(&cfg.tail, 24 + i * 8), floor);
    }
    assert_idle(&initial[1], if legacy { 1 } else { 3 }, sizes[1]);
    for i in 0..6 {
        let guardian = members.keys[5 - i].pubkey();
        assert_eq!(
            &initial[2].data()[18 + i * 32..50 + i * 32],
            guardian.as_ref()
        );
        assert_eq!(initial[3 + i].data()[9], members.rewards[i].1);
        assert_eq!(&initial[3 + i].data()[19..51], guardian.as_ref());
        assert!(initial[3 + i].data()[51..].iter().all(|&b| b == 0));
    }
    emit(
        json!({"kind":label,"initializer_cu":cu,"confirmed_votes":4,"target_rent":budget,
        "round_rent":initial[1].lamports(),"round_bytes":sizes[1],"config_version":2,
        "round_version":initial[1].data()[8]}),
    );

    // The identical direct request reaches the no-yield gate only after
    // passing the version check. Neither refusal changes the initialized vault.
    let mut direct = direct_reserve::direct();
    for m in &mut direct.accounts {
        for i in 3..9 {
            if m.pubkey == target(i) {
                m.pubkey = w.roles[7 + i].key;
            }
        }
    }
    send_checked(
        &bank,
        payer,
        None,
        &alt,
        direct,
        if legacy {
            "V1-direct-refusal"
        } else {
            "V3-no-yield"
        },
        &mut nonce,
        Some(if legacy { 6024 } else { 6043 }),
    );
    assert_eq!(targets(&bank, &w), initial);
    if legacy {
        // Keep the entire initialized vault and governance, replacing only
        // the program image in an isolated Bank. No real upgrade is sent.
        for k in w.roles[2..6]
            .iter()
            .chain(&w.roles[7..23])
            .map(|r| r.key)
            .chain(members.keys.iter().map(Signer::pubkey))
            .chain([payer.pubkey(), rent_payer.pubkey()])
        {
            g.accounts.insert(k, bank.get_account(&k).unwrap().into());
        }
        loader(&mut g, "PIV", PROGRAM, Some(w.vault));
        let (candidate, _candidate_forks) = local_bank(&g, "legacy-to-candidate");
        assert_eq!(targets(&candidate, &w), initial);
        return migrate(&candidate, &mut w, members, payer, &alt, &mut nonce);
    }
    // A new proposal proves that the initializer rejects existing state even
    // when the outer proposal has not yet been consumed by Squads.
    next_proposal(&bank, &mut w);
    let duplicate = approve_action(&bank, &w, members, payer, &alt, initializer(&w), &mut nonce);
    send(
        &bank,
        payer,
        None,
        &alt,
        transfer(&payer.pubkey(), &rent_payer.pubkey(), EXECUTE_FEE),
        "fund-replay-fee",
        &mut nonce,
    );
    send_checked(
        &bank,
        rent_payer,
        Some(&members.keys[0]),
        &alt,
        duplicate,
        "existing-config-refusal",
        &mut nonce,
        Some(6000),
    );
    assert_eq!(targets(&bank, &w), initial);
    assert_eq!(bank.get_account(&w.roles[3].key).unwrap().data()[48], 3);
    direct_reserve::rounding::fresh_start(&bank, &w, payer, &alt, &mut nonce);
    initial
}

#[test]
fn authorized_direct_v3() {
    assert_eq!(
        env::var("PIV_LIFECYCLE_PIV_SHA256").unwrap(),
        env::var("PIV1_CANDIDATE_SHA256").unwrap()
    );
    let members = Members::new();
    let payer = Keypair::new();
    let rent_payer = Keypair::new();
    let migrated = install(true, &members, &payer, &rent_payer);
    let direct = install(false, &members, &payer, &rent_payer);
    assert_eq!(
        migrated, direct,
        "All 16 initialized vault accounts must match"
    );
}

// Resolve CPI indexes against the runtime's actual message, including the
// lookup table. A balance delta alone would not prove the escrow paid directly.
fn settle_payment(
    bank: &Bank,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    nonce: &mut u32,
    settlement: Instruction,
    [reserve, team]: [Pubkey; 2],
) -> (u64, u64) {
    use solana_transaction::TransactionVerificationMode;
    let tx = direct_reserve::signed_request(bank, payer, alt, nonce, vec![settlement]);
    assert_eq!(tx.signatures.len(), 1);
    let wire = bincode::serialized_size(&tx).unwrap();
    assert!(wire <= 1232);
    let verified = bank
        .verify_transaction(tx, TransactionVerificationMode::FullVerification)
        .unwrap();
    let keys = verified.message().account_keys();
    assert_eq!(keys[0], payer.pubkey());
    let batch = bank.prepare_sanitized_batch(std::slice::from_ref(&verified));
    let (mut results, _) = bank.load_execute_and_commit_transactions(
        &batch,
        ExecutionRecordingConfig::new_single_setting(true),
        &mut Default::default(),
        Some(65_536),
    );
    let receipt = results.remove(0).unwrap();
    assert_eq!(receipt.status, Ok(()), "{:?}", receipt.log_messages);
    assert_eq!(receipt.fee_details.total_fee(), 5_000);
    let calls = &receipt.inner_instructions.as_ref().unwrap()[3];
    let flows = [
        (12, reserve, 12_341),
        (12, team, 4_079),
        (12, target(13), 418),
        (13, target(10), 209),
    ];
    assert_eq!(calls.len(), flows.len());
    for (call, (src, dest, n)) in calls.iter().zip(flows) {
        let ix = &call.instruction;
        assert_eq!(call.stack_height, 2);
        assert_eq!(keys[ix.program_id_index as usize], system_program::id());
        assert_eq!(ix.accounts.len(), 2);
        assert_eq!(keys[ix.accounts[0] as usize], target(src));
        assert_eq!(keys[ix.accounts[1] as usize], dest);
        assert_eq!(ix.data, transfer(&target(src), &dest, n).data);
    }
    (receipt.executed_units, wire)
}

// Isolated payment boundary only. The published Devnet identifiers are public
// derivation vectors. This Bank neither installs nor calls an HTFP program.
#[test]
fn htfp_payment_boundary() {
    const DECEMBER: &str = "32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d";
    const HTFP: Pubkey = Pubkey::from_str_const("EhBgdnHGhqpis7RruUvfo65yYFMTwsQE2i2K7ZrL1Svt");
    const GROSS: u64 = 20_920;
    assert_eq!(env::var("PIV_LIFECYCLE_PIV_SHA256").unwrap(), DECEMBER);
    let (reserve, bump) = Pubkey::find_program_address(&[b"sol-vault"], &HTFP);
    assert_eq!(
        reserve,
        Pubkey::from_str_const("2p6pnV9C7PvemJTdezWVGBGqouFhXxJsgU6B3ow6edU1")
    );
    let members = Members::new();
    let payer = Keypair::new();
    let rent_payer = Keypair::new();
    let (w, mut g) = funded_genesis(&members, &payer, &rent_payer, Some(reserve));
    let team = w.recipients[1];
    assert_ne!(team, reserve);
    let alt = table(&mut g, w.roles.iter().map(|r| r.key).collect());
    let (bank, _forks) = local_bank(&g, "htfp-payment");
    let get = |k| bank.get_account(&k).unwrap();
    let floor = bank.rent_collector().rent.minimum_balance(0);
    let opening = get(reserve);
    assert_eq!(opening.owner(), &system_program::id());
    assert!(!opening.executable() && opening.data().is_empty());
    assert_eq!(opening.lamports(), floor);
    assert!(bank.get_account(&HTFP).is_none());
    let mut nonce = 0;
    let action = approve_action(
        &bank,
        &w,
        &members,
        &payer,
        &alt,
        initializer(&w),
        &mut nonce,
    );
    send(
        &bank,
        &rent_payer,
        Some(&members.keys[0]),
        &alt,
        action,
        "execute",
        &mut nonce,
    );
    assert_eq!(get(w.roles[3].key).data()[48], 5);
    assert_idle(&get(target(1)), 3, 1199);
    let initial = targets(&bank, &w);
    let pristine = Config::read(&initial[0]);
    assert_eq!(pristine.prefix[8], 2);
    assert_eq!(pristine.n, [0; 19]);

    // At par, one SOL buys one part in 1001 of the pool. Raising the
    // external backing by 1001 * GROSS realizes the exact desired book gain.
    let mut deposit = deposit_sol(SOL);
    deposit.accounts[4].pubkey = payer.pubkey();
    let bootstrap = direct_reserve::rounding::sponsored(payer.pubkey(), true, SOL, SOL, 0);
    let registry = |mut ix: Instruction| {
        for m in &mut ix.accounts {
            if let Some(i) = (3..9).find(|i| m.pubkey == target(*i)) {
                m.pubkey = w.roles[7 + i].key;
            }
        }
        ix
    };
    for (label, ix) in [
        ("initial-sol", deposit.clone()),
        ("bootstrap-at-par", bootstrap),
        ("pending-sol", deposit),
        (
            "local-backing",
            transfer(&payer.pubkey(), &key(202), 1001 * GROSS),
        ),
        ("pool-maintenance", update_pool()),
        ("liquid-preparation", registry(cycle_prepare())),
    ] {
        send(&bank, &payer, None, &alt, ix, label, &mut nonce);
    }
    let (t, s, _) = pool_ratio(&get(JITO_POOL));
    let prepared = targets(&bank, &w);
    let c = Config::read(&prepared[0]);
    assert_eq!((c.n[1], c.n[2], c.n[5]), (SOL, SOL, SOL));
    assert_eq!(value(c.n[2], t, s) - c.n[1], GROSS);
    let round = prepared[1].data();
    // EscrowFunded and no prior summary. The frozen addresses follow the
    // first V3 snapshot, slippage limit and cumulative counters.
    assert_eq!((round[11], round[22]), (2, 0));
    let frozen = 23 + 27 * 8 + 2 + 16 * 8;
    assert_eq!(&round[frozen..frozen + 32], reserve.as_ref());
    assert_eq!(&round[frozen + 32..frozen + 64], team.as_ref());
    assert_eq!(prepared[12].lamports() - floor, 16_839);
    assert_eq!(get(reserve), opening);
    let team_before = get(team);
    let settle_ix = registry(settle(&w));
    assert!(settle_ix
        .accounts
        .iter()
        .all(|m| !m.is_signer && m.pubkey != HTFP));
    let mut redirected = settle_ix.clone();
    redirected
        .accounts
        .iter_mut()
        .find(|m| m.pubkey == reserve)
        .unwrap()
        .pubkey = key(220);
    let other = get(key(220));
    send_checked(
        &bank,
        &payer,
        None,
        &alt,
        redirected,
        "refuse-redirect",
        &mut nonce,
        Some(6000),
    );
    assert_eq!(targets(&bank, &w), prepared);
    assert_eq!(get(key(220)), other);
    assert_eq!(get(reserve), opening);
    assert_eq!(get(team), team_before);

    let (cu, wire) = settle_payment(
        &bank,
        &payer,
        &alt,
        &mut nonce,
        settle_ix.clone(),
        w.recipients,
    );
    let settled = targets(&bank, &w);
    assert_eq!(settled[1].data()[11], 3);
    assert_eq!(settled[12].lamports() - floor, 1);
    let mut credited = opening.clone();
    credited.set_lamports(opening.lamports() + 12_341);
    assert_eq!(get(reserve), credited);
    let mut team_after = team_before.clone();
    team_after.set_lamports(team_before.lamports() + 4_079);
    assert_eq!(get(team), team_after);
    send_checked(
        &bank,
        &payer,
        None,
        &alt,
        settle_ix,
        "refuse-repeat-payment",
        &mut nonce,
        Some(6063),
    );
    assert_eq!(targets(&bank, &w), settled);
    send(
        &bank,
        &payer,
        None,
        &alt,
        integrate(),
        "integrate",
        &mut nonce,
    );

    let final_accounts = targets(&bank, &w);
    let c = Config::read(&final_accounts[0]);
    assert_eq!(c.prefix, pristine.prefix);
    assert_eq!(c.tail, pristine.tail);
    assert_eq!(
        c.n,
        [
            1,
            2 * SOL + 4_291,
            SOL,
            SOL - 16_629,
            0,
            0,
            0,
            0,
            209,
            2 * SOL,
            GROSS,
            12_341,
            4_079,
            0,
            0,
            4_079,
            3,
            209,
            0
        ]
    );
    assert_eq!(value(c.n[2], t, s) + c.n[3], c.n[1]);
    assert_eq!(
        c.n[11] + c.n[12] + c.n[15] + c.n[16] + c.n[17] + c.n[8],
        GROSS
    );
    assert_eq!(final_accounts[1].data()[11], 0);
    assert_eq!(final_accounts[2..9], initial[2..9]);
    assert_eq!(
        [9, 10, 11, 12, 13].map(|i| final_accounts[i].lamports() - floor),
        [0, c.n[3], 0, 0, c.n[8]]
    );
    assert_eq!(units(&final_accounts[14]), SOL);
    assert_eq!(units(&final_accounts[15]), 0);
    assert_eq!(get(team), team_after);
    assert_eq!(get(reserve), credited);
    assert_eq!(bank.rent_collector().rent.minimum_balance(0), floor);
    let spendable = get(reserve).lamports() - floor;
    assert_eq!(spendable, 12_341);
    emit(
        json!({"kind":"htfp_payment_boundary","scope":"isolated Bank, PIV1 payment only",
        "elf_sha256":DECEMBER,"derivation_program":HTFP.to_string(),"reserve":reserve.to_string(),
        "seed":"sol-vault","bump":bump,"team":team.to_string(),"genesis_votes":4,
        "technical_basis":floor,"spendable_before":opening.lamports()-floor,"spendable_after":spendable,
        "recipient_signed":false,"system_transfers":4,"receiver_cpi":false,
        "escrow":target(12).to_string(),"settlement_wire_bytes":wire,"settlement_fee":5_000,
        "redirect_refused":6000,"replay_refused":6063,"settlement_cu":cu,
        "gross":c.n[10],"htfp":c.n[11],"team_paid":c.n[12],"permanent":c.n[15],
        "kif_compound":c.n[17],"kif_carry":c.n[8],"retained_dust":c.n[16],
        "contributions":c.n[9],"hwm":c.n[1],"idle":true}),
    );
}
