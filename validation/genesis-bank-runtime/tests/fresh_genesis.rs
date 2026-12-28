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

fn install(
    legacy: bool,
    members: &Members,
    payer: &Keypair,
    rent_payer: &Keypair,
) -> [AccountSharedData; 16] {
    let (mut w, extras) = external_world();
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
