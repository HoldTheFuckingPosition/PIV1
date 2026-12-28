//! The strict Testnet ELF completes an ordinary delayed round. All economic
//! account initialization takes place in genesis. Child Banks advance the
//! runtime stake history; no custody, stake or clock account is patched later.
use super::*;

fn assert_release_images(g: &GenesisConfig) {
    for (program, size, digest) in [
        (
            PROGRAM,
            891816,
            "aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279",
        ),
        (
            JITO_PROGRAM,
            1106080,
            "6c0cb7ef5da80a23c3ad85d7fec566f3cc17b815d428daec84bb916441a2a143",
        ),
        (
            STAKE,
            212056,
            "3d2d39c596ce8be2d47816b4ee5db9fc759d80fde54b08c930ad0b6daed64c2c",
        ),
        (
            TOKEN,
            108600,
            "8190d3f7ceb6cb7a7a8d8924bff89f9f611e15ce1f806f2b6237f3311a98f697",
        ),
    ] {
        let elf = &g.accounts[&program_data(program)].data[45..];
        if program == PROGRAM {
            if let Ok(candidate) = env::var("PIV1_CANDIDATE_SHA256") {
                assert_eq!(elf.len().to_string(), env::var("PIV_LIFECYCLE_PIV_BYTES").unwrap());
                assert_eq!(format!("{:x}", Sha256::digest(elf)), candidate);
                continue;
            }
        }
        assert_eq!(elf.len(), size);
        assert_eq!(format!("{:x}", Sha256::digest(elf)), digest);
    }
}

#[test]
fn exact_threshold_delayed_to_idle() {
    let payer = Keypair::new();
    let second = Keypair::new();
    const HELD: u64 = 100 * SOL;
    const INITIAL_HWM: u64 = 148 * SOL;
    const UNIT_DEBIT: u64 = SOL;
    let pending = OUTGOING - LIMIT_SHORTFALL;
    let (world, mut genesis, alt) = seeded_world(&payer, &second, LIMIT_SHORTFALL, false, 10);
    genesis.creation_time = 1_000_000;
    // A historical contribution bought 100 JitoSOL at 1.48 SOL each. The
    // opening pool now backs its unchanged 1,000 JitoSOL supply with 1,500 SOL.
    // Only the opening mark differs. Neither the pending SOL nor operations
    // funding is included in the 2 SOL of accrued yield.
    let mut ledger = Config::read(&AccountSharedData::from(
        genesis.accounts[&target(0)].clone(),
    ));
    ledger.n[1] = INITIAL_HWM;
    ledger.n[2] = HELD;
    ledger.n[9] = INITIAL_HWM;
    genesis.accounts.get_mut(&target(0)).unwrap().data = ledger.bytes();
    put64(
        &mut genesis.accounts.get_mut(&target(14)).unwrap().data,
        64,
        HELD,
    );
    put64(
        &mut genesis.accounts.get_mut(&key(203)).unwrap().data,
        64,
        1_000 * SOL - HELD - SOL,
    );
    genesis.accounts.get_mut(&key(202)).unwrap().lamports += 500 * SOL;
    put64(
        &mut genesis.accounts.get_mut(&JITO_POOL).unwrap().data,
        258,
        1_500 * SOL,
    );
    let stake_rent = genesis.rent.minimum_balance(200);
    let metadata_rent = genesis.rent.minimum_balance(LEG_SIZE);
    let floor = genesis.rent.minimum_balance(0);
    let operation_funding = 10_000_000;
    genesis.accounts.get_mut(&target(11)).unwrap().lamports += operation_funding;
    assert_release_images(&genesis);

    let directory = Path::new(&env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap()).join("grant-delayed");
    fs::create_dir_all(&directory).unwrap();
    let leader = SlotLeader {
        id: key(246),
        vote_address: key(247),
    };
    let root =
        Bank::new_with_paths_for_tests(&genesis, Some(bounded()), vec![directory], Some(leader));
    let (root, forks) = root.wrap_with_bank_forks_for_tests();
    let mut bank = Bank::new_from_parent_with_bank_forks(&forks, root, leader, 1);
    let get = |bank: &Bank, k: Pubkey| bank.get_account(&k).unwrap();
    let cfg = |bank: &Bank| Config::read(&get(bank, target(0)));
    let phase = |bank: &Bank| get(bank, target(1)).data()[11];
    let mut nonce = 0;
    let opening_payer_balance = get(&bank, payer.pubkey()).lamports();
    let mut external_fees = 0;
    let mut costs = Vec::new();
    let mut operation = |bank: &Bank, label: &str, instructions| {
        let result = step(bank, &payer, &alt, &mut nonce, label, instructions);
        external_fees += result.fee_details.total_fee();
        costs.push(
            json!({"name":label,"epoch":bank.epoch(),"cu":result.executed_units,
            "fee":result.fee_details.total_fee(),"status":format!("{:?}",result.status)}),
        );
        result
    };

    let opening = cfg(&bank);
    let (total, supply, epoch) = pool_ratio(&get(&bank, JITO_POOL));
    let gross = value(opening.n[2], total, supply) + opening.n[3] - opening.n[1];
    assert_eq!(gross, GROSS);
    assert_eq!(epoch, bank.epoch());
    assert_eq!(opening.n[9], INITIAL_HWM);
    assert_eq!(opening.n[5], pending);
    assert_eq!(opening.n[6], 0);
    assert_eq!(phase(&bank), 0);
    let pay = [5900, 1950, 200].map(|bps| value(gross, bps, 10_000));
    assert_eq!(pay.iter().sum::<u64>() - pending, LIMIT_SHORTFALL);
    let opening_recipients = world.recipients.map(|k| get(&bank, k).lamports());
    let protected_before = protected(&bank, &world);
    let direct_refusal = operation(&bank, "threshold-direct", vec![direct()]);
    assert_eq!(
        direct_refusal.status,
        Err(TransactionError::InstructionError(
            3,
            InstructionError::Custom(6074)
        ))
    );
    assert_eq!(protected_before, protected(&bank, &world));

    assert_eq!(
        operation(&bank, "prepare-delayed", vec![prepare()]).status,
        Ok(())
    );
    assert_eq!(phase(&bank), 1);
    assert_eq!(get(&bank, target(12)).lamports(), floor + pending);
    assert_eq!(get(&bank, target(9)).lamports(), floor);
    let prepared = get(&bank, target(1));
    assert_eq!(u64at(prepared.data(), 23 + 18 * 8), OUTGOING);
    assert_eq!(u64at(prepared.data(), 23 + 19 * 8), pending);
    assert_eq!(u64at(prepared.data(), 23 + 22 * 8), UNIT_DEBIT);
    let source_before = get(&bank, source(0)).lamports();
    let manager_before = units(&get(&bank, key(203)));
    let mint_before = u64at(get(&bank, JITO_MINT).data(), 36);
    let fee_payer_after_prepare = get(&bank, payer.pubkey()).lamports();
    let initiated = operation(&bank, "withdraw-and-deactivate", vec![initiate(0)]);
    assert_eq!(initiated.status, Ok(()));
    let logs = initiated.log_messages.as_ref().unwrap();
    for p in [STAKE, JITO_PROGRAM, TOKEN] {
        assert!(logs.contains(&format!("Program {p} success")));
    }
    assert!(logs
        .iter()
        .any(|line| line.contains("WithdrawStakeWithSlippage")));
    let assigned = get(&bank, stake(0));
    assert_eq!(assigned.owner(), &STAKE);
    assert_eq!(&assigned.data()[12..44], authority().as_ref());
    assert_eq!(&assigned.data()[44..76], authority().as_ref());
    assert_eq!(u64at(assigned.data(), 172), bank.epoch());
    let stake_out = u64at(assigned.data(), 156);
    assert_eq!(stake_out, LIMIT_SHORTFALL);
    assert_eq!(assigned.lamports(), stake_rent + stake_out);
    assert_eq!(get(&bank, leg(0)).lamports(), metadata_rent);
    assert_eq!(
        get(&bank, target(11)).lamports(),
        floor + operation_funding - stake_rent - metadata_rent
    );
    assert_eq!(source_before - get(&bank, source(0)).lamports(), stake_out);
    assert_eq!(HELD - units(&get(&bank, target(14))), UNIT_DEBIT);
    assert_eq!(manager_before, units(&get(&bank, key(203))));
    assert_eq!(
        mint_before - u64at(get(&bank, JITO_MINT).data(), 36),
        UNIT_DEBIT
    );
    assert_eq!(opening.n[1], cfg(&bank).n[1]);
    assert_eq!(
        fee_payer_after_prepare - get(&bank, payer.pubkey()).lamports(),
        initiated.fee_details.total_fee()
    );

    // Requests use the same instructions as a keeper. Only Agave advances time
    // and the Stake program decides when a full withdrawal can be collected.
    let first_epoch = bank.epoch();
    let mut remaining = true;
    for epoch in first_epoch + 1..=first_epoch + FINALIZATION_EPOCH_BOUND {
        let slot = bank.epoch_schedule().get_first_slot_in_epoch(epoch);
        let warped = Bank::warp_from_parent(bank, leader, slot);
        let warped = forks
            .write()
            .unwrap()
            .insert(warped)
            .clone_without_scheduler();
        bank = Bank::new_from_parent_with_bank_forks(&forks, warped, leader, slot + 1);
        assert_eq!(bank.epoch(), epoch);
        let update = operation(
            &bank,
            "update-validator-list-and-pool",
            vec![update_validators(), update_pool()],
        );
        assert_eq!(update.status, Ok(()));
        assert_eq!(pool_ratio(&get(&bank, JITO_POOL)).2, epoch);
        let before = protected(&bank, &world);
        let result = operation(&bank, "collect", vec![finalize(0)]);
        if result.status.is_ok() {
            assert!(result
                .log_messages
                .as_ref()
                .unwrap()
                .contains(&format!("Program {STAKE} success")));
            remaining = false;
            break;
        }
        assert_eq!(
            result.status,
            Err(TransactionError::InstructionError(
                3,
                InstructionError::InsufficientFunds
            ))
        );
        assert!(result
            .log_messages
            .as_ref()
            .unwrap()
            .iter()
            .any(|s| s.starts_with(&format!("Program {STAKE} failed:"))));
        assert_eq!(before, protected(&bank, &world));
        assert_eq!(get(&bank, stake(0)), assigned);
    }
    assert!(
        !remaining,
        "Stake must mature within the fixture's epoch bound"
    );
    assert_eq!(phase(&bank), 2);
    assert!(bank.get_account(&stake(0)).is_none() && bank.get_account(&leg(0)).is_none());
    assert_eq!(get(&bank, target(11)).lamports(), floor + operation_funding);
    assert_eq!(get(&bank, target(12)).lamports(), floor + OUTGOING);
    assert_eq!(cfg(&bank).n[1], INITIAL_HWM);
    let settled = operation(&bank, "settle", vec![settle(&world)]);
    assert_eq!(settled.status, Ok(()));
    assert_eq!(phase(&bank), 3);
    for (i, recipient) in world.recipients.iter().enumerate() {
        assert_eq!(
            get(&bank, *recipient).lamports() - opening_recipients[i],
            pay[i]
        );
    }
    let compound = value(gross, 1950, 10_000);
    let c = cfg(&bank);
    assert_eq!(c.n[1], INITIAL_HWM + compound);
    assert_eq!(c.n[5], pending);
    assert_eq!(c.n[9], INITIAL_HWM);
    assert_eq!(c.n[7], PRIOR_KIF + pay[2]);
    assert_eq!(
        get(&bank, target(13)).lamports(),
        floor + PRIOR_KIF + pay[2]
    );
    assert_eq!(u64at(get(&bank, target(3)).data(), 60), PRIOR_KIF + pay[2]);
    assert_eq!(u64at(get(&bank, target(3)).data(), 68), PRIOR_KIF + pay[2]);
    assert_eq!(c.n[15], compound);

    assert_eq!(
        operation(&bank, "integrate", vec![integrate()]).status,
        Ok(())
    );
    assert_eq!(phase(&bank), 0);
    let final_cfg = cfg(&bank);
    assert_eq!(final_cfg.n[1], INITIAL_HWM + compound + pending);
    assert_eq!(final_cfg.n[9], INITIAL_HWM + pending);
    assert_eq!(final_cfg.n[2], HELD - UNIT_DEBIT);
    assert_eq!(
        [
            final_cfg.n[3],
            final_cfg.n[4],
            final_cfg.n[5],
            final_cfg.n[6],
            final_cfg.n[8]
        ],
        [0; 5]
    );
    assert_eq!(final_cfg.n[7], PRIOR_KIF + pay[2]);
    assert_eq!(final_cfg.n[15], compound);
    assert_eq!(final_cfg.prepared, c.prepared);
    let (finish_t, finish_s, _) = pool_ratio(&get(&bank, JITO_POOL));
    assert_eq!(value(final_cfg.n[2], finish_t, finish_s), final_cfg.n[1]);
    for vault in [9, 10, 12] {
        assert_eq!(get(&bank, target(vault)).lamports(), floor);
    }
    assert_eq!(
        opening_payer_balance - get(&bank, payer.pubkey()).lamports(),
        external_fees
    );
    assert_eq!(external_fees, nonce as u64 * 5_000);
    let final_round = get(&bank, target(1));
    assert_eq!(final_round.data()[22], 1);
    assert_eq!(u64at(final_round.data(), 23 + 2 * 8), gross);
    assert_eq!(u64at(final_round.data(), 23 + 3 * 8), OUTGOING);
    assert_eq!(u64at(final_round.data(), 23 + 4 * 8), pending);
    assert_eq!(u64at(final_round.data(), 23 + 5 * 8), final_cfg.n[1]);
    emit(
        json!({"kind":"grant_delayed","transactions":costs,"initialGrossYield":gross,
        "initialHistoricalJitoUnits":HELD,"initialHwm":INITIAL_HWM,"initialContributions":opening.n[9],
        "externalFees":external_fees,"debitedJitoUnits":UNIT_DEBIT,"initialValueLamports":value(HELD,total,supply),
        "shortfall":LIMIT_SHORTFALL,"pendingSolRecognized":pending,"poolTotal":total,"poolSupply":supply,
        "collectedStake":stake_out,"stakeRentRestored":stake_rent,"metadataRentRestored":metadata_rent,
        "beginEpoch":first_epoch,"collectedEpoch":bank.epoch(),"paidHtfp":pay[0],"paidTeam":pay[1],
        "kifPrior":PRIOR_KIF,"kifCredit":pay[2],"finalKifLiability":final_cfg.n[7],
        "compound":compound,"finalHwm":final_cfg.n[1],"finalContributions":final_cfg.n[9],
        "finalHistoricalJitoUnits":final_cfg.n[2],"finalPhase":"Idle"}),
    );
}
