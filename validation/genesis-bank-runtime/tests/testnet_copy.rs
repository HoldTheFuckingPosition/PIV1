//! Exercise the real Loader and PIV1 instructions over copied finalized state.
//! Use local Squads keys for the Loader only. Preserve the PIV1 registry, earned
//! claims, fixed accounts, custody, pool and beneficiaries from the same slot.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::str::FromStr;

// Bind the loader to the same Squads account and Vault 0 PDA. Local votes
// require six disposable member keys, substituted in the genesis fixture only.
// No key in the PIV guardian registry or earned reward accounts is changed.
fn bind_december(w: &mut World, snapshot: &Value) {
    let ms = Pubkey::from_str_const("2fAMcdsTDRbtoGfqhAM5zf4crQFaQFjWPJ5f23UqmeE5");
    let summary = &snapshot["summary"];
    assert_eq!(summary["multisig"], ms.to_string());
    assert_eq!(summary["vault"], local_upgrade::VAULT_ZERO.to_string());
    assert_eq!(summary["index"], 4);
    assert_eq!(summary["images"]["PIV"]["slot"], "481619232");
    let row = &snapshot["multisig"];
    assert_eq!(row["owner"], SQUADS.to_string());
    let data = STANDARD.decode(row["base64"].as_str().unwrap()).unwrap();
    assert_eq!(data.len(), 330);
    assert_eq!(
        Pubkey::find_program_address(&[b"multisig", b"multisig", &data[8..40]], &SQUADS),
        (ms, data[95])
    );
    assert_eq!(u64at(&data, 78), 4);
    w.roles[2].key = ms;
    w.roles[2].data = data;
    w.roles[2].lamports = row["lamports"].as_u64().unwrap();
    let index = 5u64.to_le_bytes();
    let mut seeds: Vec<&[u8]> = vec![b"multisig", ms.as_ref(), b"transaction", &index];
    w.roles[4].key = Pubkey::find_program_address(&seeds, &SQUADS).0;
    seeds.push(b"proposal");
    w.roles[3].key = Pubkey::find_program_address(&seeds, &SQUADS).0;
    w.vault = local_upgrade::VAULT_ZERO;
    w.roles[5].key = w.vault;
    // Leave the PDA unfunded if absent. Otherwise the saved account is loaded below.
    w.roles[5].lamports = 0;
}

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
    let december = summary["images"]["PIV"]["digest"] == local_upgrade::DECEMBER;
    if december {
        bind_december(&mut w, &snapshot);
    }
    let mut g = genesis(&w, extras);
    g.rent.lamports_per_byte = summary["rent"]["0"].as_u64().unwrap() / 128;
    assert_eq!(
        g.rent.minimum_balance(1199),
        summary["rent"]["1199"].as_u64().unwrap()
    );
    let capacity = summary["images"]["PIV"]["capacity"].as_u64().unwrap();
    assert_eq!(capacity, if december { 916_744 } else { 891_816 });
    if december {
        assert_eq!(summary["programLamports"], g.rent.minimum_balance(36));
    }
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
    for id in rewards
        .into_iter()
        .chain(w.recipients)
        .chain((9..16).map(target))
        .chain([JITO_POOL, JITO_MINT, key(201), key(202), key(203)])
    {
        assert!(copied.contains_key(&id), "missing copied account {id}");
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
    if december {
        exercise_direct(&bank, &payer, &alt, &w, rewards, copied, summary, &capture);
        return;
    }
    // Historical November → December qualification included a voluntary
    // permanent contribution followed by the liquid route and SP02.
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

// This copied round is funded by the original balances alone. Only Bank
// time moves to the cadence boundary, holding the observed pool mark fixed.
fn exercise_direct(
    bank: &Bank,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    w: &World,
    rewards: [Pubkey; 6],
    mut expected: Accounts,
    summary: &Value,
    snapshot: &[u8],
) {
    let read = |id| bank.get_account(&id).unwrap();
    let check = |accounts: &Accounts| {
        for (id, account) in accounts {
            assert!(read(*id) == *account, "unexpected account change {id}");
        }
    };
    let old = config(&expected);
    let mut clock = bank.clock();
    let now = u64::try_from(clock.unix_timestamp).unwrap();
    let boundary = old.prepared.unwrap() + 864_000;
    let prepared = now.max(boundary);
    let (total, supply, epoch) = pool_ratio(&expected[&JITO_POOL]);
    let gross = value(old.n[2], total, supply) + old.n[3] + old.n[6] - old.n[1];
    let [h, t, k] = [5900, 1950, 200].map(|bps| value(gross, bps, 10_000));
    let liquid = old.n[5] + old.n[6];
    let gap = h + t + k - liquid;
    assert!((1..LIMIT_SHORTFALL).contains(&gap));
    let opening = bank.get_balance(&payer.pubkey());
    let mut nonce = 100;
    let mut send = |name: &str, mut ix: Instruction, refusal: Option<u32>| {
        for m in &mut ix.accounts {
            if let Some(i) = (3..9).find(|i| m.pubkey == target(*i)) {
                m.pubkey = rewards[i - 3];
            }
        }
        let tx = step(bank, payer, alt, &mut nonce, name, vec![ix]);
        assert_eq!(tx.fee_details.total_fee(), 5000);
        let expected = match refusal {
            Some(code) => Err(TransactionError::InstructionError(
                3,
                InstructionError::Custom(code),
            )),
            None => Ok(()),
        };
        assert_eq!(tx.status, expected, "{name}");
        tx
    };
    if now < boundary {
        send("copy_cadence", direct(), Some(6038));
        check(&expected);
        clock.unix_timestamp = i64::try_from(boundary).unwrap();
        bank.set_sysvar_for_tests(&clock);
    }
    let rs = send("copy_direct", direct(), None);
    let logs = rs.log_messages.unwrap();
    for program in [JITO_PROGRAM, STAKE, TOKEN] {
        assert!(logs.contains(&format!("Program {program} success")));
    }
    let remaining = units(&read(target(14)));
    let spent = old.n[2] - remaining;
    let debit_book = value(old.n[2], total, supply) - value(remaining, total, supply);
    assert!(spent > 0 && debit_book <= gap && debit_book > 0);
    if remaining > 0 {
        assert!(value(old.n[2], total, supply) - value(remaining - 1, total, supply) > gap);
    }
    let fee_param = |k: &str| summary[k].as_str().unwrap().parse::<u64>().unwrap();
    let n = fee_param("solFeeNumerator");
    let d = fee_param("solFeeDenominator");
    assert!(u128::from(n) * 10000 <= u128::from(d) * 100);
    let fee_units = if n == 0 {
        0
    } else {
        u64::try_from((u128::from(spent) * u128::from(n)).div_ceil(u128::from(d))).unwrap()
    };
    let burned = spent - fee_units;
    let output = expected[&key(202)].lamports() - read(key(202)).lamports();
    let cost = debit_book - output;
    assert_eq!(output, value(burned, total, supply));
    assert!(output > 0 && cost * 10_000 <= debit_book * 100);
    let net = liquid + output;
    let escrow = expected[&target(12)].lamports();
    assert_eq!(read(target(12)).lamports(), escrow + net);
    let header = read(target(1));
    let header = header.data();
    assert_eq!(
        (header[11], u64at(header, 14), header[22]),
        (2, old.n[0], 1)
    );
    // With a completed summary the full V1 prefix ends at byte 891.
    assert_eq!(header[891], 1);
    assert_eq!(
        [892, 900, 908, 916].map(|p| u64at(header, p)),
        [spent, debit_book, output, output]
    );
    assert_eq!(&header[457..489], w.recipients[0].as_ref());
    assert_eq!(&header[489..521], w.recipients[1].as_ref());
    assert_eq!(&header[561..753], &expected[&target(2)].data()[18..210]);
    assert_eq!(&header[753..755], &[0, 0]); // No heartbeat in the copied period.
    let post = (total - output, supply - burned, epoch);
    assert_eq!(pool_ratio(&read(JITO_POOL)), post);
    let manager = units(&expected[&key(203)]);
    let mint = u64at(expected[&JITO_MINT].data(), 36);
    assert_eq!(units(&read(key(203))), manager + fee_units);
    assert_eq!(u64at(read(JITO_MINT).data(), 36), mint - burned);

    let [htfp, team, kif] =
        [(5900, h), (1950, t), (200, k)].map(|(bps, cap)| value(net, bps, 8050).min(cap));
    let allocated = htfp + team + kif;
    let remainder = net - allocated;
    let compound = (old.n[8] + kif) / 2;
    let carry = old.n[8] + kif - compound;
    let dust = gross - t - allocated - cost;
    let sd = send("copy_settle", settle(w), None);
    assert_eq!(read(target(1)).data()[11], 3);
    assert_eq!(read(target(12)).lamports(), escrow + remainder);
    for (id, amount) in w.recipients.into_iter().zip([htfp, team]) {
        credit(&mut expected, id, amount);
        assert_eq!(read(id), expected[&id]);
    }
    let ip = send("copy_integrate", integrate(), None);
    let contribution = old.n[5] + value(old.n[4], post.0, post.1);
    let mut next = old.clone();
    next.prepared = Some(prepared);
    next.n[0] += 1;
    next.n[1] += t + dust + compound + contribution;
    next.n[2] = remaining + old.n[4];
    next.n[3] += remainder + compound;
    next.n[4..7].fill(0);
    next.n[8] = carry;
    for (i, delta) in [
        (9, contribution),
        (10, gross),
        (11, htfp),
        (12, team),
        (15, t),
        (16, dust),
        (17, compound),
    ] {
        next.n[i] += delta;
    }
    let coverage = value(next.n[2], post.0, post.1) + next.n[3];
    assert!(coverage >= next.n[1]);
    write_config(&mut expected, next.clone());
    let mut idle = expected[&target(1)].data()[..23].to_vec();
    for word in [
        old.n[0],
        prepared,
        gross,
        allocated,
        contribution,
        next.n[1],
        0,
        0,
        0,
        0,
        carry,
    ] {
        append(&mut idle, word);
    }
    idle.resize(1199, 0);
    bytes(&mut expected, target(1), idle);
    debit(&mut expected, key(202), output);
    debit(&mut expected, target(9), old.n[5]);
    debit(&mut expected, target(10), old.n[6]);
    credit(&mut expected, target(10), remainder + compound);
    credit(&mut expected, target(13), kif);
    debit(&mut expected, target(13), compound);
    for (id, offset, amount) in [
        (target(14), 64, next.n[2]),
        (target(15), 64, 0),
        (key(203), 64, manager + fee_units),
        (JITO_MINT, 36, mint - burned),
        (JITO_POOL, 258, post.0),
        (JITO_POOL, 266, post.1),
    ] {
        let mut data = expected[&id].data().to_vec();
        put64(&mut data, offset, amount);
        bytes(&mut expected, id, data);
    }
    // Exact equality covers all five technical balances, individual rewards,
    // the registry, pool, reserve, escrow, recipients and the entire Idle V3.
    check(&expected);
    send("copy_replay", integrate(), Some(6034));
    check(&expected);
    let fees = opening - bank.get_balance(&payer.pubkey());
    assert_eq!(fees, if now < boundary { 25_000 } else { 20_000 });
    emit(json!({"kind":"upgraded_direct_copy","slot":summary["slot"],
        "snapshot_sha256":hex(&Sha256::digest(snapshot)),"accounts":expected.len(),
        "timestamp":now,"synthetic_preparation":prepared,"epoch":epoch,"cadence_6038":now<boundary,
        "gross":gross,"gap":gap,"spent":spent,"book_debit":debit_book,"fee_units":fee_units,
        "burned":burned,"received":output,"cost":cost,"htfp":htfp,"team":team,"compound":t,
        "net_kif":kif,"carry_before":old.n[8],"kif_compound":compound,"carry":carry,"earned":old.n[7],
        "retained_dust":dust,"settlement_remainder":remainder,"hwm_before":old.n[1],
        "hwm":next.n[1],"coverage":coverage,"contributions":next.n[9],"sequence":next.n[0],
        "cu":[rs.executed_units,sd.executed_units,ip.executed_units],"fees":fees,
        "idle":true,"replay_6034":true,"economic_accounts_reconciled":true}));
}
