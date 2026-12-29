//! Exercise the actual dispatchers against separately instantiated, fully
//! backed V2/V3 Banks. The small vectors use a historical ratio and an
//! illustrative 1/1000 fee. No public account is loaded or modified.
use super::*;

const DECEMBER: &str = "32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d";
const DEFAULT: &str = "2cd389fd4c911b31a107bfda801edd48e3fa3df8a0845c72b9e82ec539b7d225";
const DUE: u64 = 16_839;

fn small_position(g: &mut GenesisConfig, pending: u64) {
    let (total, supply, held) = (4_475_683_546_497, 3_335_426_200_786, 111_801_254);
    let mut c = Config::read(&AccountSharedData::from(g.accounts[&target(0)].clone()));
    c.n[1] = 150_000_998;
    c.n[2] = held;
    c.n[3] = 1;
    c.n[5] = pending;
    c.n[9] = c.n[1];
    g.accounts.get_mut(&target(0)).unwrap().data = c.bytes();
    let rent = g.rent.minimum_balance(0);
    g.accounts.get_mut(&target(9)).unwrap().lamports = rent + pending;
    g.accounts.get_mut(&target(10)).unwrap().lamports = rent + 1;
    put64(&mut g.accounts.get_mut(&target(14)).unwrap().data, 64, held);
    put64(
        &mut g.accounts.get_mut(&JITO_MINT).unwrap().data,
        36,
        supply,
    );
    put64(
        &mut g.accounts.get_mut(&key(203)).unwrap().data,
        64,
        supply - held - SOL,
    );
    // Keep both validator delegations, stake rent and the other holder's SOL.
    g.accounts.get_mut(&key(202)).unwrap().lamports += total - 1_000 * SOL;
    let pool = &mut g.accounts.get_mut(&JITO_POOL).unwrap().data;
    put64(pool, 258, total);
    put64(pool, 266, supply);
}

pub(super) fn compare_dispatch() {
    let digest = env::var("PIV1_CANDIDATE_SHA256").unwrap();
    let profile = match digest.as_str() {
        DECEMBER => "december",
        DEFAULT => "default",
        _ => panic!("unrecognized dispatcher image"),
    };
    let prototype = profile == "december";
    for gap in [
        0,
        1,
        2,
        100,
        1_000,
        DUE,
        LIMIT_SHORTFALL - 1,
        LIMIT_SHORTFALL,
        LIMIT_SHORTFALL + 1,
    ] {
        let payer = Keypair::new();
        let other = Keypair::new();
        let (w, mut g, alt) = seeded_world(&payer, &other, gap, false, 10);
        g.creation_time = 1_000_000;
        if gap <= DUE {
            small_position(&mut g, if gap == 0 { SOL } else { DUE - gap });
        }
        let pool = &mut g.accounts.get_mut(&JITO_POOL).unwrap().data;
        put64(pool, 402, 1_000);
        put64(pool, 410, 1);
        // At the direct reference point, put all but 16,820 spendable
        // lamports in delegated stake. The pool remains fully backed.
        let refill = u64::from(gap == DUE && prototype);
        if refill != 0 {
            let reserve = g.accounts.get_mut(&key(202)).unwrap();
            let moved = reserve.lamports - STAKE_RENT - 16_820;
            reserve.lamports -= moved;
            let source = g.accounts.get_mut(&source(0)).unwrap();
            source.lamports += moved;
            put64(&mut source.data, 156, 6 * SOL + moved);
            let delegated = source.lamports;
            put64(
                &mut g.accounts.get_mut(&key(201)).unwrap().data,
                9,
                delegated,
            );
        }
        let operations = if gap == LIMIT_SHORTFALL {
            10_000_000
        } else {
            0
        };
        g.accounts.get_mut(&target(11)).unwrap().lamports += 10_000_000 - operations;
        let floor = g.rent.minimum_balance(0);
        let elf = &g.accounts[&program_data(PROGRAM)].data[45..];
        assert_eq!(format!("{:x}", Sha256::digest(elf)), digest);
        let dir =
            Path::new(&env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap()).join(format!("route-{gap}"));
        fs::create_dir_all(&dir).unwrap();
        let leader = SlotLeader {
            id: key(246),
            vote_address: key(247),
        };
        let root = Bank::new_with_paths_for_tests(&g, Some(bounded()), vec![dir], Some(leader));
        let (root, forks) = root.wrap_with_bank_forks_for_tests();
        let bank = Bank::new_from_parent_with_bank_forks(&forks, root, leader, 1);
        let get = |k| bank.get_account(&k).unwrap();
        let cfg = || Config::read(&get(target(0)));
        let old = cfg();
        let (total, supply, epoch) = pool_ratio(&get(JITO_POOL));
        assert_eq!(epoch, bank.epoch());
        let gross = value(old.n[2], total, supply) + old.n[3] - old.n[1];
        assert_eq!(gross, if gap <= DUE { 20_920 } else { GROSS });
        let due = [5900, 1950, 200]
            .map(|bps| value(gross, bps, 10_000))
            .iter()
            .sum::<u64>();
        assert_eq!(old.n[6], 0);
        assert_eq!(due.saturating_sub(old.n[5]), gap);
        assert_eq!(
            units(&get(target(14))) + units(&get(key(221))) + units(&get(key(203))),
            supply
        );
        let reserve = get(key(202)).lamports();
        assert_eq!(
            reserve - STAKE_RENT + get(source(0)).lamports() + get(source(1)).lamports(),
            total
        );
        let manager = units(&get(key(203)));
        let wallet = get(payer.pubkey()).lamports();
        let mut nonce = 0;
        let mut checks = vec![];
        let mut run = |bank: &Bank,
                       name: &str,
                       ix: Instruction,
                       expected: Option<InstructionError>| {
            let before = protected(bank, &w);
            let result = step(bank, &payer, &alt, &mut nonce, name, vec![ix]);
            let fee = result.fee_details.total_fee();
            assert_eq!(fee, 5_000);
            assert_eq!(
                result.status,
                expected
                    .clone()
                    .map_or(Ok(()), |e| Err(TransactionError::InstructionError(3, e))),
                "{profile} {gap} {name}"
            );
            if expected.is_some() {
                assert!(
                    protected(bank, &w) == before,
                    "{name} mutated accounts on refusal"
                );
            }
            checks.push(json!({"case":name,"result":format!("{:?}",result.status),"fee":fee,"cu":result.executed_units}));
            result
        };
        // Refusing calls run first so each selector sees the same Idle state.
        let code = |n| Some(InstructionError::Custom(n));
        // Retry each refusal only after a real external System transfer.
        // Neither the rent advance nor a pool refill credits PIV1 principal.
        let transfer =
            |to, n| solana_system_interface::instruction::transfer(&payer.pubkey(), &to, n);
        if refill != 0 {
            assert_eq!(reserve - STAKE_RENT, 16_820);
            run(&bank, "RS01_illiquid", direct(), code(6076));
            run(&bank, "restore_reserve", transfer(key(202), refill), None);
            assert_eq!(get(key(202)).lamports(), reserve + refill);
            assert_eq!(cfg(), old);
        }
        if operations != 0 {
            run(&bank, "PW01_missing_rent", prepare(), code(6020));
            run(
                &bank,
                "fund_operations",
                transfer(target(11), operations),
                None,
            );
            assert_eq!(get(target(11)).lamports(), floor + operations);
            assert_eq!(cfg(), old);
        }
        if gap > 0 {
            run(&bank, "PD01", cycle_prepare(), code(6145));
        }
        if gap < LIMIT_SHORTFALL {
            run(&bank, "PW01", prepare(), code(6074));
        }
        let reserve_error = match gap {
            _ if !prototype => Some(InstructionError::InvalidInstructionData),
            0 | 1 | LIMIT_SHORTFALL.. => code(6074),
            2 | 100 | 1_000 => code(6077),
            _ => None,
        };
        let direct_open = reserve_error.is_none();
        let response = run(&bank, "RS01", direct(), reserve_error);
        if direct_open {
            let logs = response.log_messages.unwrap();
            for id in [JITO_PROGRAM, STAKE, TOKEN] {
                assert!(logs.contains(&format!("Program {id} success")));
            }
        }
        let spent = old.n[2] - units(&get(target(14)));
        let debit = value(old.n[2], total, supply) - value(old.n[2] - spent, total, supply);
        let fee_units = units(&get(key(203))) - manager;
        let output = reserve + refill - get(key(202)).lamports();
        if direct_open {
            assert!(spent > 0 && debit <= gap);
            assert!(
                value(old.n[2], total, supply) - value(old.n[2] - spent - 1, total, supply) > gap
            );
            assert_eq!(fee_units, spent.div_ceil(1_000));
            assert_eq!(output, value(spent - fee_units, total, supply));
            assert_eq!(supply - u64at(get(JITO_MINT).data(), 36), spent - fee_units);
            assert_eq!(
                pool_ratio(&get(JITO_POOL)),
                (total - output, supply - spent + fee_units, epoch)
            );
            if gap == DUE {
                assert_eq!(
                    (spent, debit, fee_units, output),
                    (12_549, 16_839, 13, 16_821)
                );
            }
        } else {
            assert_eq!((spent, debit, fee_units, output), (0, 0, 0, 0));
        }

        let mut new_contribution = 0;
        if gap == 1 {
            let mut retired = direct();
            retired.data = b"PIV1JS01\x01".to_vec();
            run(
                &bank,
                "JS01",
                retired,
                Some(InstructionError::InvalidInstructionData),
            );
            // An ordinary new permanent deposit supplies the last lamport.
            // Neither SP02 nor a direct transfer into the queue is involved.
            let mut contribution = deposit_sol(1);
            contribution.accounts[4].pubkey = payer.pubkey();
            run(&bank, "DS01", contribution, None);
            new_contribution = 1;
            assert_eq!(get(target(9)).lamports(), floor + DUE);
            let mut expected = old.clone();
            expected.n[5] += 1;
            assert_eq!(cfg(), expected);
        }
        if gap <= 1 {
            run(&bank, "PD01", cycle_prepare(), None);
        } else if gap >= LIMIT_SHORTFALL {
            run(&bank, "PW01", prepare(), None);
        }
        let prepared = get(target(1));
        let phase = prepared.data()[11];
        let pending = old.n[5] + new_contribution;
        let initial_escrow = get(target(12)).lamports() - floor;
        let mut dust = 0;
        if direct_open || gap <= 1 {
            assert_eq!(phase, 2);
            assert_eq!(initial_escrow, pending.min(due) + output);
            let h = value(initial_escrow, 5900, 8050).min(value(gross, 5900, 10_000));
            let team = value(initial_escrow, 1950, 8050).min(value(gross, 1950, 10_000));
            let kif = value(initial_escrow, 200, 8050).min(value(gross, 200, 10_000));
            let beneficiaries = w.recipients.map(|k| get(k).lamports());
            run(&bank, "SD01", settle(&w), None);
            assert_eq!(get(w.recipients[0]).lamports(), beneficiaries[0] + h);
            assert_eq!(get(w.recipients[1]).lamports(), beneficiaries[1] + team);
            assert_eq!(get(target(13)).lamports(), floor + PRIOR_KIF + kif);
            assert_eq!(cfg().n[7], PRIOR_KIF + kif);
            assert_eq!(
                get(target(12)).lamports() - floor,
                initial_escrow - h - team - kif
            );
            run(&bank, "IP01", integrate(), None);
            let next = cfg();
            assert_eq!(next.n[9], old.n[9] + pending);
            assert_eq!(next.n[2], old.n[2] - spent);
            assert_eq!(next.n[5], 0);
            assert_eq!(next.n[0], old.n[0] + 1);
            assert_eq!(get(target(1)).data()[11], 0);
            let compound = value(gross, 1950, 10_000);
            dust = gross - compound - h - team - kif - (debit - output);
            assert_eq!(next.n[16], old.n[16] + dust);
            assert_eq!(next.n[1], old.n[1] + pending + compound + dust);
            let (t, s, _) = pool_ratio(&get(JITO_POOL));
            assert!(next.n[3] + value(next.n[2], t, s) >= next.n[1]);
            assert_eq!(get(target(9)).lamports(), floor);
            assert_eq!(get(target(12)).lamports(), floor);
            if gap == 1 {
                run(&bank, "IP01_replay", integrate(), code(6034));
                run(&bank, "PD01_cadence", cycle_prepare(), code(6038));
            }
        } else if gap >= LIMIT_SHORTFALL {
            assert_eq!(phase, 1);
            assert_eq!(initial_escrow, pending);
            assert_eq!(u64at(prepared.data(), 23 + 22 * 8), gap);
            assert_eq!(get(target(11)).lamports(), floor + 10_000_000);
        } else {
            assert_eq!(phase, 0);
            assert_eq!(cfg(), old);
        }
        if gap == 1_000 {
            // Advance only the local Bank. No pool update has occurred.
            let slot = bank.epoch_schedule().get_first_slot_in_epoch(epoch + 1);
            let stale = Bank::new_from_parent_with_bank_forks(&forks, bank.clone(), leader, slot);
            assert!(stale.epoch() > pool_ratio(&stale.get_account(&JITO_POOL).unwrap()).2);
            run(&stale, "PD01_stale", cycle_prepare(), code(6046));
        }
        let fees = 5_000 * checks.len() as u64;
        let current = forks.read().unwrap().working_bank();
        assert_eq!(
            wallet - current.get_balance(&payer.pubkey()),
            fees + new_contribution + refill + operations
        );
        emit(
            json!({"kind":"readiness_route","profile":profile,"gap":gap,"gross":gross,"due":due,
            "pending":old.n[5],"new_contribution":new_contribution,"phase_after_prepare":phase,
            "external_reserve_refill":refill,"external_operations_funding":operations,
            "spent":spent,"book_debit":debit,"fee_units":fee_units,"received":output,"cost":debit-output,
            "escrow_after_prepare":initial_escrow,"hwm_before":old.n[1],"hwm_after":cfg().n[1],
            "fee_book":value(fee_units,total,supply),"rounding":debit-output-value(fee_units,total,supply),
            "retained_dust":dust,"contribution_delta":cfg().n[9]-old.n[9],"fees":fees,"checks":checks}),
        );
    }
}
