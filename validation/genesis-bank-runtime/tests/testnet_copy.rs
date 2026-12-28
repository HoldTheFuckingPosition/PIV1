//! Exercise the real Loader and PIV1 instructions over copied finalized state.
//! Use local Squads keys for the Loader only. Preserve the PIV1 registry, earned
//! claims, fixed accounts, custody, pool and beneficiaries from the same slot.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::str::FromStr;

#[test]
fn upgrade_initialized_copy() {
    let capture = fs::read(env::var("PIV1_TESTNET_SNAPSHOT").unwrap()).unwrap();
    let snapshot: Value = serde_json::from_slice(&capture).unwrap();
    let summary = &snapshot["summary"];
    assert_eq!(
        summary["genesis"],
        "4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY"
    );
    for role in ["PIV", "POOL", "STAKE", "TOKEN", "CALLER"] {
        let local = if role == "PIV" { "LEGACY" } else { role };
        assert_eq!(
            summary["images"][role]["digest"],
            env::var(format!("PIV_LIFECYCLE_{local}_SHA256")).unwrap()
        );
    }
    let payer = Keypair::new();
    let (mut w, extras) = external_world();
    let mut g = genesis(&w, extras);
    g.rent.lamports_per_byte = summary["rent"]["0"].as_u64().unwrap() / 128;
    assert_eq!(
        g.rent.minimum_balance(1199),
        summary["rent"]["1199"].as_u64().unwrap()
    );
    let capacity = summary["images"]["PIV"]["capacity"].as_u64().unwrap();
    assert_eq!(capacity, 891_816);
    assert_eq!(
        summary["programDataLamports"].as_u64().unwrap(),
        g.rent.minimum_balance(
            UpgradeableLoaderState::size_of_programdata_metadata() + capacity as usize
        )
    );
    let mut copied = Accounts::new();
    for (id, row) in snapshot["accounts"].as_object().unwrap() {
        let key = Pubkey::from_str(id).unwrap();
        let owner = Pubkey::from_str(row["owner"].as_str().unwrap()).unwrap();
        let data = STANDARD.decode(row["base64"].as_str().unwrap()).unwrap();
        let a = account(owner, row["lamports"].as_u64().unwrap(), data);
        copied.insert(key, a.clone());
        g.accounts.insert(key, a.into());
    }
    let cfg = copied[&target(0)].data();
    assert_eq!(&cfg[8..11], &[2, 1, 0]);
    assert_eq!(copied[&target(1)].data().len(), 1199);
    assert_eq!(copied[&target(1)].data()[8], 3);
    assert_eq!(copied[&target(1)].data()[11], 0);
    // Config stores 22 public keys beginning at byte 22.
    w.recipients =
        [19, 20].map(|i| Pubkey::new_from_array(cfg[22 + 32 * i..54 + 32 * i].try_into().unwrap()));
    let registry = copied[&target(2)].data();
    let rewards = std::array::from_fn::<_, 6, _>(|i| {
        Pubkey::find_program_address(
            &[
                b"guardian-reward",
                &registry[18 + i * 32..50 + i * 32],
                &registry[10..18],
                &[i as u8],
            ],
            &PROGRAM,
        )
        .0
    });
    for id in rewards.into_iter().chain(w.recipients) {
        assert!(copied.contains_key(&id));
    }
    g.accounts.insert(
        payer.pubkey(),
        account(system_program::id(), 10 * SOL, vec![]).into(),
    );
    let alt = grant_recovery::table(&mut g, copied.keys().copied().collect());
    let (bank, _forks) = local_upgrade::upgrade(&w, g, &payer);
    for (k, a) in &copied {
        assert!(
            bank.get_account(k).as_ref() == Some(a),
            "upgrade changed {k}"
        );
    }
    // Reproduce the observed epoch and timestamp in the isolated Bank. No
    // change to the pool mark, contributions, HWM or prior-cycle yield.
    let mut clock = bank.clock();
    clock.epoch = summary["epoch"].as_str().unwrap().parse().unwrap();
    clock.unix_timestamp = summary["timestamp"].as_str().unwrap().parse().unwrap();
    bank.set_sysvar_for_tests(&clock);
    let read = |key| bank.get_account(&key).unwrap();
    let ledger = || Config::read(&read(target(0)));
    let old = ledger();
    let (t, s, epoch) = pool_ratio(&read(JITO_POOL));
    assert_eq!(epoch, clock.epoch);
    let gross = value(old.n[2], t, s) + old.n[3] + old.n[6] - old.n[1];
    let due = gross * 5900 / 10000 + gross * 1950 / 10000 + gross * 200 / 10000;
    assert!(due > 0 && due < SOL);
    let mut nonce = 100;
    let mut send = |label: &str, mut ix: Instruction| {
        for m in &mut ix.accounts {
            if let Some(i) = (3..9).find(|i| m.pubkey == target(*i)) {
                m.pubkey = rewards[i - 3];
            }
        }
        let result = step(&bank, &payer, &alt, &mut nonce, label, vec![ix]);
        assert_eq!(result.status, Ok(()), "{label}");
    };
    let mut deposit = deposit_sol(SOL);
    deposit.accounts[4].pubkey = payer.pubkey();
    send("copy_contribution", deposit);
    let mut pending = old.clone();
    pending.n[5] += SOL;
    assert_eq!(ledger(), pending);
    let balances = || w.recipients.map(|k| bank.get_balance(&k));
    let before = balances();
    let escrow = bank.get_balance(&target(12));
    let kif = bank.get_balance(&target(13));
    send("copy_prepare", cycle_prepare());
    assert_eq!(read(target(1)).data()[11], 2);
    assert_eq!(bank.get_balance(&target(12)), escrow + due);
    send("copy_settle", settle(&w));
    assert_eq!(read(target(1)).data()[11], 3);
    let paid_h = balances()[0] - before[0];
    let paid_t = balances()[1] - before[1];
    let net_kif = (due * 200 / 8050).min(gross * 200 / 10000);
    assert_eq!(paid_h, (due * 5900 / 8050).min(gross * 5900 / 10000));
    assert_eq!(paid_t, (due * 1950 / 8050).min(gross * 1950 / 10000));
    // Settlement leaves the unpaid floor remainder in escrow until integration.
    let remainder = due - paid_h - paid_t - net_kif;
    assert_eq!(bank.get_balance(&target(12)), escrow + remainder);
    send("copy_integrate", integrate());
    assert_eq!(bank.get_balance(&target(12)), escrow);
    let next = ledger();
    assert_eq!(next.n[9], old.n[9] + SOL);
    assert_eq!(next.n[10], old.n[10] + gross);
    assert_eq!(next.n[0], old.n[0] + 1);
    assert_eq!(&next.n[4..6], &[0, 0]);
    assert_eq!(next.n[7], old.n[7]); // prior earned claims, no new heartbeats
    assert_eq!(next.n[8], (old.n[8] + net_kif).div_ceil(2));
    assert_eq!(bank.get_balance(&target(13)), kif + next.n[8] - old.n[8]);
    assert_eq!(
        next.n[1],
        old.n[1] + SOL + gross - paid_h - paid_t - next.n[8] + old.n[8]
    );
    assert_eq!(next.n[1], next.n[3] + value(next.n[2], t, s));
    assert_eq!(read(target(1)).data()[11], 0);
    rounding::place_copy(&bank, &payer, &alt, &mut nonce, next.n[3]);
    assert_eq!(ledger().n[1], next.n[1]);
    assert_eq!(ledger().n[9], next.n[9]);
    emit(
        json!({"kind":"upgraded_copy","snapshot_sha256":hex(&Sha256::digest(&capture)),
        "slot":summary["slot"],"accounts":copied.len(),"gross":gross,"htfp":paid_h,"team":paid_t,
        "net_kif":net_kif,"settlement_remainder":remainder,"carry":next.n[8],"liability":next.n[7],"hwm":next.n[1],
        "cumulative_contributions":next.n[9],"sequence":next.n[0],"idle":true}),
    );
}
