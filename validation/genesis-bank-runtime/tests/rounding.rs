//! Local signed Bank checks for the protected conversion and bootstrap ABIs.
//! The archived ELF and the candidate both run strict_deposit_regression.
//! Synthetic ledgers below isolate the pool ratios. Only fresh_start relies
//! on a real local Squads-authorized, directly initialized Config V2 / Idle V3.
use super::*;

const TESTNET: (u64, u64) = (4_475_658_794_555, 3_335_425_462_948);
const MAINNET_RATIO: (u64, u64) = (9_756_406_519_054_302, 7_396_813_286_900_396);
const PAR: (u64, u64) = (1_000 * SOL, 1_000 * SOL);
const EXISTING: u64 = 111_801_254;

pub(crate) fn sponsored(sponsor: Pubkey, initial: bool, amount: u64, minimum: u64, cap: u64) -> Instruction {
    let mut ix = compound_deposit(amount, minimum);
    ix.data[..8].copy_from_slice(if initial { b"PIV1IB02" } else { b"PIV1SP02" });
    append(&mut ix.data, cap);
    if initial {
        ix.accounts[2].is_writable = true;
        ix.accounts[8].is_writable = true;
    }
    ix.accounts.push(meta(target(2), false, false));
    ix.accounts.push(meta(sponsor, true, true));
    ix
}

// Retain every nonzero account including the complete pool, all protected
// accounts and the payer. Avoid dumping executable bytes into failure logs.
fn capture(bank: &Bank) -> Accounts {
    let mut rows = Accounts::new();
    bank.scan_all_accounts(|item| {
        if let Some((id, a, _)) = item {
            if a.lamports() != 0 {
                assert!(rows.insert(*id, a).is_none());
            }
        }
    })
    .unwrap();
    rows
}

fn reconcile(
    bank: &Bank,
    name: &str,
    payer: Pubkey,
    result: &CommittedTransaction,
    mut expected: Accounts,
) {
    let fee = result.fee_details.total_fee();
    assert_eq!(fee, 5_000);
    debit(&mut expected, payer, fee);
    let actual = capture(bank);
    assert_eq!(actual.len(), expected.len(), "{name}");
    for (address, state) in expected {
        assert!(
            actual.get(&address) == Some(&state),
            "{name}: account delta at {address}"
        );
    }
}

struct Trial<'a> {
    bank: &'a Bank,
    payer: &'a Keypair,
    alt: &'a AddressLookupTableAccount,
    nonce: &'a mut u32,
}

impl Trial<'_> {
    fn config(&self) -> Config {
        Config::read(&self.bank.get_account(&target(0)).unwrap())
    }

    fn send(&mut self, label: &str, ixs: Vec<Instruction>) -> CommittedTransaction {
        let r = step(self.bank, self.payer, self.alt, self.nonce, label, ixs);
        assert_eq!(r.status, Ok(()), "{label}: {:?}", r.log_messages);
        r
    }

    fn refusal(&mut self, label: &str, ix: Instruction, code: u32) {
        self.expect_error(label, ix, InstructionError::Custom(code));
    }

    fn expect_error(&mut self, label: &str, ix: Instruction, error: InstructionError) {
        let expected = capture(self.bank);
        let r = step(self.bank, self.payer, self.alt, self.nonce, label, vec![ix]);
        assert_eq!(
            r.status,
            Err(TransactionError::InstructionError(3, error)),
            "{label}"
        );
        assert!(r
            .inner_instructions
            .as_ref()
            .unwrap()
            .iter()
            .all(|a| a.is_empty()));
        reconcile(self.bank, label, self.payer.pubkey(), &r, expected);
    }

    fn contribute(&mut self, native: u64, tokens: u64) {
        let mut ixs = vec![];
        if native != 0 {
            let mut ix = deposit_sol(native);
            ix.accounts[4].pubkey = self.payer.pubkey();
            ixs.push(ix);
        }
        if tokens != 0 {
            let mut ix = deposit_token(tokens);
            ix.accounts[5].pubkey = self.payer.pubkey();
            ixs.push(ix);
        }
        let old = self.config();
        self.send("commit_contribution", ixs);
        let mut expected = old;
        expected.n[4] += tokens;
        expected.n[5] += native;
        assert_eq!(self.config(), expected);
    }

    // Calibrate against the exact successful call without committing it, then
    // use a smaller CU budget to interrupt the actual pool invocation. A strict
    // log-order check rules out a preflight or early validation failure.
    fn interrupt_pool(&mut self, label: &str, ix: Instruction, system_transfers: usize) {
        let expected = capture(self.bank);
        let tx = signed_request(self.bank, self.payer, self.alt, &mut 0, vec![ix.clone()]);
        let tx = self
            .bank
            .verify_transaction(tx, TransactionVerificationMode::FullVerification)
            .unwrap();
        let sim = self.bank.simulate_transaction_unchecked(&tx, true);
        assert_eq!(sim.result, Ok(()), "{label}: {:?}", sim.logs);
        let pool_cost = sim
            .logs
            .iter()
            .find(|line| line.starts_with(&format!("Program {JITO_PROGRAM} consumed ")))
            .unwrap();
        let mut words = pool_cost.split_whitespace();
        let cost: u32 = words.nth(3).unwrap().parse().unwrap();
        let available: u32 = words.nth(1).unwrap().parse().unwrap();
        let mut budget_cut = available - cost / 2;
        let r = step(
            self.bank,
            self.payer,
            self.alt,
            &mut budget_cut,
            label,
            vec![ix],
        );
        assert!(matches!(
            r.status,
            Err(TransactionError::InstructionError(
                3,
                InstructionError::ComputationalBudgetExceeded
                    | InstructionError::ProgramFailedToComplete
            ))
        ));
        let logs = r.log_messages.as_ref().unwrap();
        let entered = logs
            .iter()
            .position(|l| *l == format!("Program {JITO_PROGRAM} invoke [2]"))
            .unwrap();
        let success = format!("Program {} success", system_program::id());
        assert_eq!(
            logs[..entered].iter().filter(|l| **l == success).count(),
            system_transfers
        );
        assert!(logs[entered..]
            .iter()
            .any(|l| l.starts_with(&format!("Program {JITO_PROGRAM} failed"))));
        reconcile(self.bank, label, self.payer.pubkey(), &r, expected);
    }

    // Independent byte-level receipt for both startup and historical placement.
    fn place(
        &mut self,
        label: &str,
        initial: bool,
        amount: u64,
        cap: Option<u64>,
        expected_d: u64,
    ) {
        let mut accounts = capture(self.bank);
        let mut next = config(&accounts);
        let (t, s, _) = pool_ratio(&accounts[&JITO_POOL]);
        let minted = value(amount, s, t);
        let payer = self.payer.pubkey();
        let ix = match cap {
            Some(cap) => sponsored(payer, initial, amount, minted, cap),
            None => compound_deposit(amount, minted),
        };
        let mut events = Vec::new();
        let event = |name: &str, source: Option<Pubkey>, values: &[u64]| {
            let mut raw = Sha256::digest(format!("event:{name}").as_bytes())[..8].to_vec();
            raw.extend(target(0).as_ref());
            if let Some(key) = source {
                raw.extend(key.as_ref());
            }
            for &v in values {
                append(&mut raw, v);
            }
            format!("Program data: {}", insuff_base64(&raw))
        };
        if initial {
            assert_eq!(next.n[1..4], [0, 0, 0]);
            assert_eq!(next.n[5], amount);
            let tokens = next.n[4];
            next.n[1] = amount + value(tokens, t, s);
            next.n[2] = tokens;
            next.n[3] = amount;
            next.n[4] = 0;
            next.n[5] = 0;
            next.n[9] = next.n[1];
            events.push(event(
                "InitialContributionsBootstrapped",
                None,
                &[amount, tokens, next.n[1]],
            ));
            debit(&mut accounts, target(9), amount);
            credit(&mut accounts, target(10), amount);
            token_delta(&mut accounts, target(15), -(tokens as i64));
            token_delta(&mut accounts, target(14), tokens as i64);
        }
        let before = next.n[3] + value(next.n[2], t, s);
        let gain = value(next.n[2] + minted, t + amount, s + minted) - value(next.n[2], t, s);
        assert_eq!(amount - gain, expected_d);
        assert!(expected_d <= cap.unwrap_or_default());
        next.n[2] += minted;
        next.n[3] = next.n[3] - amount + expected_d;
        let after = next.n[3] + value(next.n[2], t + amount, s + minted);
        assert_eq!(before, after);
        events.push(match cap {
            Some(cap) => event(
                "SponsoredSolStaked",
                Some(payer),
                &[amount, minted, cap, expected_d, before, after],
            ),
            None => event("PendingSolStaked", None, &[amount, minted, before, after]),
        });
        write_config(&mut accounts, next);
        debit(&mut accounts, payer, expected_d);
        credit(&mut accounts, target(10), expected_d);
        debit(&mut accounts, target(10), amount);
        credit(&mut accounts, key(202), amount);
        token_delta(&mut accounts, target(14), minted as i64);
        let mut pool = accounts[&JITO_POOL].data().to_vec();
        put64(&mut pool, 258, t + amount);
        put64(&mut pool, 266, s + minted);
        bytes(&mut accounts, JITO_POOL, pool);
        let mut mint = accounts[&JITO_MINT].data().to_vec();
        let supply = u64at(&mint, 36);
        put64(&mut mint, 36, supply + minted);
        bytes(&mut accounts, JITO_MINT, mint);
        let r = self.send(label, vec![ix]);
        let logs = r.log_messages.as_ref().unwrap();
        assert!(logs
            .iter()
            .any(|line| line == "Program log: Instruction: DepositSolWithSlippage"));
        let entered = logs
            .iter()
            .position(|l| *l == format!("Program {JITO_PROGRAM} invoke [2]"))
            .unwrap();
        let success = format!("Program {} success", system_program::id());
        let transfers = logs.iter().filter(|l| **l == success).count();
        assert_eq!(
            transfers,
            1 + usize::from(initial) + usize::from(expected_d > 0)
        );
        assert!(logs[entered..]
            .iter()
            .any(|l| *l == format!("Program {JITO_PROGRAM} success")));
        assert_eq!(
            logs.iter()
                .filter(|l| l.starts_with("Program data: "))
                .cloned()
                .collect::<Vec<_>>(),
            events
        );
        reconcile(self.bank, label, payer, &r, accounts);
        emit(
            json!({"kind":"principal_receipt","case":label,"amount":amount,"minted":minted,
            "cap":cap,"correction":expected_d,"before":before,"after":after,"gain":gain,
            "queue":self.config().n[3],"hwm":self.config().n[1],"all_accounts_verified":true}),
        );
    }
}

// Reuse the production-sized validator list and verified external executables.
// The opening ledger is synthetic. Preserve mint supply and stake backing.
fn trial(
    label: &str,
    (total, supply): (u64, u64),
    historical: u64,
    units: u64,
    shared: bool,
    run: impl FnOnce(&mut Trial<'_>, &Keypair),
) {
    let payer = Keypair::new();
    let other = Keypair::new();
    let shortfall = if shared { 1 } else { 1_000_000 };
    let (w, mut g, alt) = seeded_world(&payer, &other, shortfall, false, 0);
    assert_eq!(w.shared, shared);
    let floor = g.rent.minimum_balance(0);
    let mut c = Config::read(&g.accounts[&target(0)].clone().into());
    c.n = [0; 19];
    c.n[1] = historical + value(units, total, supply);
    c.n[2] = units;
    c.n[3] = historical;
    c.n[9] = c.n[1];
    if units != 0 {
        c.n[6] = 77;
        c.n[7] = PRIOR_KIF;
        c.n[8] = 7;
        c.n[13] = PRIOR_KIF;
        c.n[18] = 77;
    } else {
        g.accounts.get_mut(&target(3)).unwrap().data = w.state_bytes()[3].clone();
    }
    g.accounts.get_mut(&target(0)).unwrap().data = c.bytes();
    g.accounts.get_mut(&target(9)).unwrap().lamports = floor;
    g.accounts.get_mut(&target(10)).unwrap().lamports = floor + historical + c.n[6];
    g.accounts.get_mut(&target(13)).unwrap().lamports = floor + c.n[7] + c.n[8];
    put64(
        &mut g.accounts.get_mut(&target(14)).unwrap().data,
        64,
        units,
    );
    g.accounts.get_mut(&key(221)).unwrap().data = token(payer.pubkey(), SOL);
    put64(
        &mut g.accounts.get_mut(&key(203)).unwrap().data,
        64,
        supply - units - SOL,
    );
    put64(
        &mut g.accounts.get_mut(&JITO_MINT).unwrap().data,
        36,
        supply,
    );
    let pool = &mut g.accounts.get_mut(&JITO_POOL).unwrap().data;
    put64(pool, 258, total);
    put64(pool, 266, supply);
    g.accounts.get_mut(&key(202)).unwrap().lamports = total - 12 * SOL - STAKE_RENT;
    // Build the old SOL-only opening through IB01 itself. Copy its actual
    // ledger, custody and payer into the candidate Bank without bootstrapping
    // again. The archived-only suite also runs with its original image.
    if historical > 0 && units == 0 {
        let expected = c.clone();
        c.n = [0; 19];
        g.accounts.get_mut(&target(0)).unwrap().data = c.bytes();
        g.accounts.get_mut(&target(10)).unwrap().lamports = floor;
        if env::var_os("PIV1_CANDIDATE_SHA256").is_some() {
            loader(&mut g, "LEGACY", PROGRAM, Some(w.vault));
        }
        let (old, _old_forks) = crate::grant_recovery::local_bank(&g, &format!("{label}-archive"));
        let mut opening = Trial {
            bank: &old,
            payer: &payer,
            alt: &alt,
            nonce: &mut 0,
        };
        opening.contribute(historical, 0);
        opening.send("archived_sol_only_bootstrap", vec![bootstrap()]);
        assert_eq!(opening.config(), expected);
        for id in (0..16).map(target).chain([payer.pubkey()]) {
            g.accounts.insert(id, old.get_account(&id).unwrap().into());
        }
        loader(&mut g, "PIV", PROGRAM, Some(w.vault));
    }
    let (bank, _forks) = crate::grant_recovery::local_bank(&g, label);
    let mut nonce = 0;
    run(
        &mut Trial {
            bank: &bank,
            payer: &payer,
            alt: &alt,
            nonce: &mut nonce,
        },
        &other,
    );
}

#[test]
fn strict_deposit_regression() {
    for (name, ratio, minted) in [
        ("testnet_strict", TESTNET, 745_236_760),
        ("mainnet_ratio_strict", MAINNET_RATIO, 758_149_352),
    ] {
        trial(name, ratio, SOL, 0, true, |t, _| {
            t.refusal(name, compound_deposit(SOL, minted), 6033);
        });
    }
    trial("par_strict", PAR, SOL, 0, false, |t, _| {
        t.place("par_strict", false, SOL, None, 0);
    });
}

#[test]
fn legacy_deposits_and_rollback() {
    trial("testnet_legacy", TESTNET, SOL, 0, true, |t, other| {
        let sponsor = t.payer.pubkey();
        t.refusal("already_bootstrapped", bootstrap(), 6026);
        t.refusal(
            "already_bootstrapped_atomic",
            sponsored(sponsor, true, SOL, 0, 2),
            6026,
        );
        let ix = |cap| sponsored(sponsor, false, SOL, 745_236_760, cap);
        for cap in [0, 1] {
            t.refusal("under_cap", ix(cap), 6033);
        }
        let mut missing = ix(2);
        *missing.accounts.last_mut().unwrap() = meta(other.pubkey(), true, false);
        t.expect_error(
            "unsigned_sponsor",
            missing,
            InstructionError::MissingRequiredSignature,
        );
        let mut wrong = ix(2);
        let registry = wrong.accounts.len() - 2;
        wrong.accounts[registry].pubkey = target(3);
        t.refusal("wrong_registry", wrong, 6016);
        // Leave the fee payer with a single transaction fee plus its rent
        // floor. A valid signature alone cannot authorize an unfunded debit.
        let mut poor = Trial {
            bank: t.bank,
            payer: other,
            alt: t.alt,
            nonce: t.nonce,
        };
        let spare = t.bank.get_balance(&other.pubkey())
            - t.bank.rent_collector().rent.minimum_balance(0)
            - 10_000;
        poor.send(
            "reserve_fee_and_rent",
            vec![solana_system_interface::instruction::transfer(
                &other.pubkey(),
                &sponsor,
                spare,
            )],
        );
        poor.expect_error(
            "insolvent_sponsor",
            sponsored(other.pubkey(), false, SOL, 745_236_760, 2),
            InstructionError::InsufficientFunds,
        );
        t.refusal(
            "minimum_too_high",
            sponsored(sponsor, false, SOL, 745_236_761, 2),
            6032,
        );
        t.interrupt_pool("rollback_after_sponsor", ix(2), 1);
        t.place("testnet_exact_cap", false, SOL, Some(2), 2);
        let c = t.config();
        assert_eq!((c.n[1], c.n[2], c.n[3], c.n[9]), (SOL, 745_236_760, 2, SOL));
        t.refusal("queue_spent", ix(2), 6028);
    });
    trial("mainnet_ratio", MAINNET_RATIO, SOL, 0, false, |t, _| {
        t.place("mainnet_ratio_high_cap", false, SOL, Some(23), 1);
    });
    // Scale both sides equally to keep the pool larger than the validator stakes.
    trial(
        "high_ratio",
        (3_501 * SOL, 1000 * SOL),
        7,
        0,
        true,
        |t, _| {
            t.place("high_ratio", false, 7, Some(4), 4);
        },
    );
    trial("existing", TESTNET, SOL, EXISTING, false, |t, _| {
        t.place("existing_high_cap", false, SOL, Some(3), 1);
    });
    trial("repeat", TESTNET, 2 * SOL, EXISTING, true, |t, _| {
        // Pending assets, prior-cycle yield and KIF remain separate.
        t.contribute(15, 41);
        t.place("existing_zero_cap", false, SOL - 1, Some(0), 0);
        t.place("existing_next", false, SOL, Some(1), 1);
    });
}

#[test]
fn atomic_startup() {
    trial("sol", TESTNET, 0, 0, true, |t, other| {
        let sponsor = t.payer.pubkey();
        let open = |amount, cap| sponsored(sponsor, true, amount, 0, cap);
        t.contribute(1, 0);
        let mut early = Trial {
            bank: t.bank,
            payer: other,
            alt: t.alt,
            nonce: t.nonce,
        };
        early.refusal("early_legacy_call", bootstrap(), 6026);
        t.refusal("zero_minted", open(1, 5), 6032);
        t.contribute(SOL - 1, 0);
        t.refusal("legacy_sol_bypass", bootstrap(), 6026);
        t.refusal("partial_start", open(SOL - 1, 5), 6026);
        t.refusal("start_cap_too_low", open(SOL, 1), 6033);
        t.interrupt_pool("rollback_after_bootstrap", open(SOL, 2), 2);
        t.place("aggregate_and_retry", true, SOL, Some(2), 2);
        t.refusal("startup_replay", open(SOL, 2), 6026);
        t.refusal("legacy_replay", bootstrap(), 6026);
    });
    trial("mixed", TESTNET, 0, 0, false, |t, _| {
        t.contribute(SOL, EXISTING);
        t.place("mixed_start", true, SOL, Some(3), 1);
        assert_eq!(t.config().n[9], SOL + 150_021_120);
    });
    trial(
        "jito_only",
        (1_000 * SOL, 2_000 * SOL),
        0,
        0,
        false,
        |t, _| {
            t.contribute(0, 1);
            t.refusal("zero_token_book", bootstrap(), 6026);
            t.contribute(0, 1);
            t.send("jito_only_start", vec![bootstrap()]);
            let c = t.config();
            assert_eq!((c.n[1], c.n[2], c.n[4], c.n[9]), (1, 2, 0, 1));
            t.refusal("jito_only_replay", bootstrap(), 6026);
        },
    );
}

// Called only after fresh_genesis proves direct initialization. A real local
// transfer into the external pool reserve followed by SPL UpdateStakePoolBalance
// changes the mark. No PIV1 ledger, Clock, HWM or yield field is injected.
pub(crate) fn fresh_start(
    bank: &Bank,
    w: &World,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    nonce: &mut u32,
) {
    let mut t = Trial {
        bank,
        payer,
        alt,
        nonce,
    };
    let get = |k| bank.get_account(&k).unwrap();
    let guardians = |mut ix: Instruction| {
        for m in &mut ix.accounts {
            for i in 3..9 {
                if m.pubkey == target(i) {
                    m.pubkey = w.roles[7 + i].key;
                    break;
                }
            }
        }
        ix
    };
    let beneficiaries = w.recipients.map(|k| get(k).lamports());
    let kif = get(target(13)).lamports();
    let escrow = get(target(12)).lamports();
    assert_eq!(pool_ratio(&get(JITO_POOL)), (PAR.0, PAR.1, 0));
    t.contribute(SOL, 0);
    t.place("fresh_place", true, SOL, Some(0), 0);
    t.contribute(SOL, 0);
    t.refusal("cannot_bootstrap_later", bootstrap(), 6026);
    assert_eq!(t.config().n[9], SOL);
    let add_backing =
        solana_system_interface::instruction::transfer(&payer.pubkey(), &key(202), 1_001_000_000);
    t.send("external_pool_backing", vec![add_backing, update_pool()]);
    let (total, supply, _) = pool_ratio(&get(JITO_POOL));
    assert_eq!((total, supply), (1_002_001_000_000, 1_001 * SOL));
    assert_eq!(value(SOL, total, supply) - SOL, 1_000_000);
    t.send("fresh_prepare", vec![guardians(cycle_prepare())]);
    assert_eq!(get(target(1)).data()[11], 2);
    assert_eq!(get(target(12)).lamports() - escrow, 805_000);
    t.send("fresh_settle", vec![guardians(settle(w))]);
    assert_eq!(
        w.recipients.map(|k| get(k).lamports()),
        [beneficiaries[0] + 590_000, beneficiaries[1] + 195_000]
    );
    assert_eq!(get(target(13)).lamports() - kif, 10_000);
    assert_eq!(get(target(12)).lamports(), escrow);
    t.send("fresh_integrate", vec![integrate()]);
    let c = t.config();
    assert_eq!(
        c.n,
        [
            1,
            2_000_205_000,
            SOL,
            999_205_000,
            0,
            0,
            0,
            0,
            10_000,
            2 * SOL,
            1_000_000,
            590_000,
            195_000,
            0,
            0,
            195_000,
            0,
            10_000,
            0
        ]
    );
    assert_eq!(c.n[3] + value(c.n[2], total, supply), c.n[1]);
    t.place("fresh_reinvest", false, c.n[3], Some(1), 1);
    let round = get(target(1));
    assert_eq!(
        (
            round.data().len(),
            round.data()[8],
            round.data()[11],
            round.data()[22]
        ),
        (1199, 3, 0, 1)
    );
}

// Exercise the same byte-level oracle on a separate copy of the public
// accounts. Never derive the cap from an RPC at signing time in a live client.
pub(crate) fn place_copy(
    bank: &Bank,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    nonce: &mut u32,
    amount: u64,
) {
    let mut trial = Trial {
        bank,
        payer,
        alt,
        nonce,
    };
    let c = trial.config();
    let (t, s, _) = pool_ratio(&bank.get_account(&JITO_POOL).unwrap());
    let q = c.n[2];
    let minted = value(amount, s, t);
    let d = amount + value(q, t, s) - value(q + minted, t + amount, s + minted);
    trial.place("copy_reinvest", false, amount, Some(d), d);
}
