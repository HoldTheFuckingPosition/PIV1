//! D-114 local-only, signed, six-member Squads v4 recovery qualification.
//! Each opening incident is hypothetical. No Testnet signing material is used.
use super::direct_reserve::{rounding::place_copy, step};
use super::*;
use solana_instruction::AccountMeta;
use solana_keypair::Keypair;
use solana_message::{v0, AddressLookupTableAccount, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::{versioned::VersionedTransaction, TransactionVerificationMode};

const LOSS: u64 = 77;
const PROPOSAL_INDEX: u64 = 19;
const VAULT_INDEX: u8 = 7;
const ELF: &str = "aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279";
const SQUADS_ELF: &str = "95d0811d25f9df7d21f230e34ce93fcb37d22a9b4fe1365f07cd339e9ad165f1";

pub(super) struct Members {
    pub(super) keys: [Keypair; 6],
    pub(super) rewards: [(Pubkey, u8); 6],
}

impl Members {
    pub(super) fn new() -> Self {
        let mut keys = std::array::from_fn::<_, 6, _>(|_| Keypair::new());
        keys.sort_by_key(|k| k.pubkey());
        // The base fixture registers the reverse of the sorted Squads order.
        let rewards = std::array::from_fn(|i| {
            Pubkey::find_program_address(
                &[
                    b"guardian-reward",
                    keys[5 - i].pubkey().as_ref(),
                    &0u64.to_le_bytes(),
                    &[i as u8],
                ],
                &PROGRAM,
            )
        });
        Self { keys, rewards }
    }

    fn replace_roles(&self, mut ix: Instruction) -> Instruction {
        ix.accounts.retain(|m| m.pubkey != key(204));
        for m in &mut ix.accounts {
            for (i, (reward, _)) in self.rewards.iter().enumerate() {
                if m.pubkey == target(3 + i) {
                    m.pubkey = *reward;
                }
            }
        }
        ix
    }

    pub(super) fn multisig(&self, w: &World, g: &mut GenesisConfig) {
        let m = &mut g.accounts.get_mut(&w.roles[2].key).unwrap().data;
        m[74..78].copy_from_slice(&0u32.to_le_bytes());
        put64(m, 78, PROPOSAL_INDEX - 1);
        for (i, k) in self.keys.iter().enumerate() {
            m[100 + 33 * i..132 + 33 * i].copy_from_slice(k.pubkey().as_ref());
        }
        // The proposal, transaction buffer and votes will be created by Squads.
        g.accounts.remove(&w.roles[3].key);
        g.accounts.remove(&w.roles[4].key);
    }

    fn initialize(&self, w: &World, g: &mut GenesisConfig) {
        self.multisig(w, g);
        for i in 0..6 {
            let owner = self.keys[5 - i].pubkey();
            let reg = &mut g.accounts.get_mut(&target(2)).unwrap().data;
            reg[18 + i * 32..50 + i * 32].copy_from_slice(owner.as_ref());
            let mut a = g.accounts.remove(&target(3 + i)).unwrap();
            a.data[9] = self.rewards[i].1;
            a.data[19..51].copy_from_slice(owner.as_ref());
            g.accounts.insert(self.rewards[i].0, a);
            g.accounts
                .insert(owner, account(system_program::id(), SOL, vec![]).into());
        }
    }
}

pub(super) fn table(g: &mut GenesisConfig, mut keys: Vec<Pubkey>) -> AddressLookupTableAccount {
    keys.sort();
    keys.dedup();
    let alt = AddressLookupTableAccount {
        key: key(236),
        addresses: keys,
    };
    let mut data = vec![1, 0, 0, 0];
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
    alt
}

pub(super) fn send(
    bank: &Bank,
    payer: &Keypair,
    member: Option<&Keypair>,
    alt: &AddressLookupTableAccount,
    ix: Instruction,
    label: &str,
    nonce: &mut u32,
) -> u64 {
    send_checked(bank, payer, member, alt, ix, label, nonce, None)
}

pub(super) fn send_checked(
    bank: &Bank,
    payer: &Keypair,
    member: Option<&Keypair>,
    alt: &AddressLookupTableAccount,
    ix: Instruction,
    label: &str,
    nonce: &mut u32,
    refusal: Option<u32>,
) -> u64 {
    *nonce += 1;
    let ixs = [
        ComputeBudgetInstruction::set_compute_unit_limit(LIMIT - *nonce),
        ComputeBudgetInstruction::request_heap_frame(HEAP),
        ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(8 * 1024 * 1024),
        ix,
    ];
    let msg = VersionedMessage::V0(
        v0::Message::try_compile(
            &payer.pubkey(),
            &ixs,
            std::slice::from_ref(alt),
            bank.last_blockhash(),
        )
        .unwrap(),
    );
    let signers: Vec<_> = std::iter::once(payer).chain(member).collect();
    let tx = VersionedTransaction::try_new(msg, &signers).unwrap();
    let message_bytes = tx.message.serialize().len();
    let signature = tx.signatures[0].to_string();
    let size = bincode::serialized_size(&tx).unwrap();
    assert!(size <= 1232, "{label}: {size}");
    let tx = bank
        .verify_transaction(tx, TransactionVerificationMode::FullVerification)
        .unwrap();
    let batch = bank.prepare_sanitized_batch(std::slice::from_ref(&tx));
    let (mut rs, _) = bank.load_execute_and_commit_transactions(
        &batch,
        ExecutionRecordingConfig::new_single_setting(true),
        &mut Default::default(),
        Some(65_536),
    );
    let r = rs.remove(0).unwrap();
    let expected = match refusal {
        Some(code) => Err(TransactionError::InstructionError(
            3,
            InstructionError::Custom(code),
        )),
        None => Ok(()),
    };
    assert_eq!(r.status, expected, "{label}: {:?}", r.log_messages);
    assert_eq!(r.fee_details.total_fee(), 5_000 * signers.len() as u64);
    if matches!(label, "execute" | "loader-upgrade") {
        let inner = if label == "loader-upgrade" {
            bpf_loader_upgradeable::id()
        } else {
            PROGRAM
        };
        let l = r.log_messages.as_ref().unwrap();
        assert!(
            l.contains(&format!("Program {SQUADS} invoke [1]"))
                && l.contains(&format!("Program {inner} invoke [2]"))
                && l.contains(&format!("Program {inner} success"))
                && l.contains(&format!("Program {SQUADS} success"))
        );
    }
    emit(
        json!({"kind":"grant_recovery_step","stage":label,"status":format!("{:?}",r.status),"cu":r.executed_units,"wire_bytes":size,"message_bytes":message_bytes,"signers":signers.len(),"fee_lamports":r.fee_details.total_fee(),
            "local_signature":signature,"logs":r.log_messages}),
    );
    r.executed_units
}

fn sq(name: &str, accounts: Vec<AccountMeta>, args: Vec<u8>) -> Instruction {
    let mut data = Sha256::digest(format!("global:{name}").as_bytes())[..8].to_vec();
    data.extend(args);
    Instruction {
        program_id: SQUADS,
        accounts,
        data,
    }
}

fn vec_bytes(b: &[u8]) -> Vec<u8> {
    let mut r = (b.len() as u32).to_le_bytes().to_vec();
    r.extend(b);
    r
}

pub(super) fn approve_action(
    bank: &Bank,
    w: &World,
    members: &Members,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    ix: Instruction,
    nonce: &mut u32,
) -> Instruction {
    let ms = w.roles[2].key;
    let proposal = w.roles[3].key;
    let tx = w.roles[4].key;
    let membership = bank.get_account(&ms).unwrap();
    assert_eq!(membership.owner(), &SQUADS);
    let data = membership.data();
    let index = u64at(data, 78) + 1;
    assert_eq!(u16::from_le_bytes(data[72..74].try_into().unwrap()), 4);
    assert_eq!(data[94], 0); // No optional rent collector in this local fixture.
    assert_eq!(u32::from_le_bytes(data[96..100].try_into().unwrap()), 6);
    for (i, member) in members.keys.iter().enumerate() {
        let start = 100 + i * 33;
        assert_eq!(&data[start..start + 32], member.pubkey().as_ref());
    }
    let creator = members.keys[0].pubkey();
    let payer_key = payer.pubkey();
    let sys = system_program::id();
    // Compile the one stored instruction in Squads' compact wire format.
    // PIV1 includes itself as an account. The native Loader does not.
    let mut ordered = ix.accounts.clone();
    let upgrade = ix.program_id == bpf_loader_upgradeable::id();
    if upgrade {
        assert_eq!(ix.data, 3u32.to_le_bytes());
        assert!(!ordered.iter().any(|m| m.pubkey == ix.program_id));
        ordered.push(meta(ix.program_id, false, false));
    } else {
        assert_eq!(ix.program_id, PROGRAM);
    }
    ordered.sort_by_key(|m| match (m.is_signer, m.is_writable) {
        (true, true) => 0,
        (true, false) => 1,
        (false, true) => 2,
        (false, false) => 3,
    });
    let idx = |k| ordered.iter().position(|m| m.pubkey == k).unwrap() as u8;
    let mut compact = vec![
        ordered.iter().filter(|m| m.is_signer).count() as u8,
        ordered
            .iter()
            .filter(|m| m.is_signer && m.is_writable)
            .count() as u8,
        ordered
            .iter()
            .filter(|m| !m.is_signer && m.is_writable)
            .count() as u8,
        ordered.len() as u8,
    ];
    for m in &ordered {
        compact.extend(m.pubkey.as_ref());
    }
    compact.extend([1, idx(ix.program_id), ix.accounts.len() as u8]);
    for m in &ix.accounts {
        compact.push(idx(m.pubkey));
    }
    compact.extend((ix.data.len() as u16).to_le_bytes());
    compact.extend(&ix.data);
    compact.push(0);
    let mut act = |name: &str, metas: Vec<AccountMeta>, args, which: usize| {
        send(
            bank,
            payer,
            Some(&members.keys[which]),
            alt,
            sq(name, metas, args),
            name,
            nonce,
        )
    };
    if upgrade {
        // The small Loader message fits in a direct Squads creation.
        // The current Testnet copy retains Vault 0. Earlier synthetic fixtures
        // use index 7. Derive and check the actual signer before any vote.
        let vault_index = [0, VAULT_INDEX]
            .into_iter()
            .find(|&index| {
                Pubkey::find_program_address(
                    &[b"multisig", ms.as_ref(), b"vault", &[index]],
                    &SQUADS,
                )
                .0 == w.vault
            })
            .expect("unrecognized Squads vault");
        assert!(ix
            .accounts
            .iter()
            .any(|m| m.is_signer && m.pubkey == w.vault));
        let mut args = vec![vault_index, 0];
        args.extend(vec_bytes(&compact));
        args.push(0);
        act(
            "vault_transaction_create",
            vec![
                meta(ms, true, false),
                meta(tx, true, false),
                meta(creator, false, true),
                meta(payer_key, true, true),
                meta(sys, false, false),
            ],
            args,
            0,
        );
    } else {
        let buffer = Pubkey::find_program_address(
            &[
                b"multisig",
                ms.as_ref(),
                b"transaction_buffer",
                creator.as_ref(),
                &[1],
            ],
            &SQUADS,
        )
        .0;
        let mut args = vec![1, VAULT_INDEX];
        args.extend(Sha256::digest(&compact));
        args.extend((compact.len() as u16).to_le_bytes());
        args.extend(vec_bytes(&compact[..700]));
        let buffer_keys = vec![
            meta(ms, false, false),
            meta(buffer, true, false),
            meta(creator, false, true),
        ];
        let mut create_keys = buffer_keys.clone();
        create_keys.extend([meta(payer_key, true, true), meta(sys, false, false)]);
        act("transaction_buffer_create", create_keys, args, 0);
        act(
            "transaction_buffer_extend",
            buffer_keys,
            vec_bytes(&compact[700..]),
            0,
        );
        let mut args = vec![VAULT_INDEX, 0];
        args.extend(vec_bytes(&[0; 6]));
        args.push(0);
        act(
            "vault_transaction_create_from_buffer",
            vec![
                meta(ms, true, false),
                meta(tx, true, false),
                meta(creator, false, true),
                meta(payer_key, true, true),
                meta(sys, false, false),
                meta(buffer, true, false),
                meta(creator, true, true),
            ],
            args,
            0,
        );
    }
    let stored = bank.get_account(&tx).unwrap();
    assert_eq!(stored.owner(), &SQUADS);
    let mut args = index.to_le_bytes().to_vec();
    args.push(0);
    act(
        "proposal_create",
        vec![
            meta(ms, false, false),
            meta(proposal, true, false),
            meta(creator, false, true),
            meta(payer_key, true, true),
            meta(sys, false, false),
        ],
        args,
        0,
    );
    for i in 0..4 {
        act(
            "proposal_approve",
            vec![
                meta(ms, false, false),
                meta(members.keys[i].pubkey(), true, true),
                meta(proposal, true, false),
            ],
            vec![0],
            i,
        );
        let proposal = bank.get_account(&proposal).unwrap();
        assert_eq!(proposal.data()[48], if i == 3 { 3 } else { 1 });
        assert_eq!(
            u32::from_le_bytes(proposal.data()[58..62].try_into().unwrap()),
            (i + 1) as u32
        );
        for (slot, k) in members.keys[..=i].iter().enumerate() {
            assert_eq!(
                &proposal.data()[62 + 32 * slot..94 + 32 * slot],
                k.pubkey().as_ref()
            );
        }
    }
    assert_eq!(bank.get_account(&tx).unwrap(), stored);
    let mut outer = vec![
        meta(ms, false, false),
        meta(proposal, true, false),
        meta(tx, false, false),
        meta(creator, false, true),
    ];
    outer.extend(ordered.iter().map(|m| {
        meta(
            m.pubkey,
            m.is_writable || m.pubkey == proposal,
            m.is_signer && m.pubkey != w.vault,
        )
    }));
    sq("vault_transaction_execute", outer, vec![])
}

fn signed_recovery(
    bank: &Bank,
    w: &World,
    members: &Members,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    ix: Instruction,
    nonce: &mut u32,
) -> u64 {
    let execute = approve_action(bank, w, members, payer, alt, ix, nonce);
    assert_eq!(execute.accounts[4].pubkey, w.vault);
    assert_eq!(execute.accounts[5].pubkey, target(1));
    let proposal = w.roles[3].key;
    let tx = w.roles[4].key;
    let stored = bank.get_account(&tx).unwrap();
    let cu = send(
        bank,
        payer,
        Some(&members.keys[0]),
        alt,
        execute,
        "execute",
        nonce,
    );
    assert_eq!(bank.get_account(&proposal).unwrap().data()[48], 5);
    assert_eq!(bank.get_account(&tx).unwrap(), stored);
    cu
}

pub(super) fn local_bank(
    g: &GenesisConfig,
    label: &str,
) -> (
    std::sync::Arc<Bank>,
    std::sync::Arc<std::sync::RwLock<solana_runtime::bank_forks::BankForks>>,
) {
    let path = Path::new(&env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap()).join(label);
    fs::create_dir_all(&path).unwrap();
    let leader = SlotLeader {
        id: key(246),
        vote_address: key(247),
    };
    let (root, forks) =
        Bank::new_with_paths_for_tests(g, Some(bounded()), vec![path], Some(leader))
            .wrap_with_bank_forks_for_tests();
    let bank = Bank::new_from_parent_with_bank_forks(&forks, root, leader, 1);
    if g.creation_time != 1_000_000 {
        let mut clock = bank.clock();
        clock.unix_timestamp = 1_000_000;
        bank.set_sysvar_for_tests(&clock);
    }
    (bank, forks)
}

fn rd(bank: &Bank, k: Pubkey) -> AccountSharedData {
    bank.get_account(&k).unwrap()
}

// Both actual withdrawals use the same zero stake-fee, par pool. The incident
// affects collection of the first delegation only, not the original burn.
fn withdraw_leg(
    bank: &Bank,
    payer: &Keypair,
    alt: &AddressLookupTableAccount,
    members: &Members,
    index: u8,
    nonce: &mut u32,
) -> u64 {
    let i = u64::from(index);
    let balances = || {
        [
            bank.get_balance(&source(index)),
            units(&rd(bank, target(14))),
            u64at(rd(bank, JITO_MINT).data(), 36),
            pool_ratio(&rd(bank, JITO_POOL)).0,
            pool_ratio(&rd(bank, JITO_POOL)).1,
        ]
    };
    let before = balances();
    let manager = rd(bank, key(203));
    let operating = bank.get_balance(&target(11));
    let result = step(
        bank,
        payer,
        alt,
        nonce,
        if i == 0 {
            "initiate_first"
        } else {
            "initiate_remaining"
        },
        vec![members.replace_roles(initiate(i))],
    );
    assert_eq!(result.status, Ok(()));
    let logs = result.log_messages.unwrap();
    for program in [JITO_PROGRAM, STAKE, TOKEN] {
        assert!(logs.contains(&format!("Program {program} success")));
    }
    assert!(logs
        .iter()
        .any(|line| line.contains("WithdrawStakeWithSlippage")));
    let assigned = rd(bank, stake(i));
    assert_eq!(assigned.owner(), &STAKE);
    assert_eq!(&assigned.data()[12..44], authority().as_ref());
    assert_eq!(&assigned.data()[44..76], authority().as_ref());
    assert_eq!(u64at(assigned.data(), 172), bank.epoch());
    let amount = u64at(assigned.data(), 156);
    assert!(amount > 0);
    assert_eq!(balances(), before.map(|n| n - amount));
    assert_eq!(rd(bank, key(203)), manager);
    assert_eq!(assigned.lamports(), u64at(assigned.data(), 4) + amount);
    assert_eq!(
        operating - bank.get_balance(&target(11)),
        assigned.lamports() - amount + rd(bank, leg(i)).lamports()
    );
    amount
}

fn scenario(partial: bool) {
    let payer = Keypair::new();
    let other = Keypair::new();
    let members = Members::new();
    let (w, mut g, _) =
        super::direct_reserve::seeded_world(&payer, &other, 1_510_000_000, false, 10);
    g.creation_time = 1_000_000;
    members.initialize(&w, &mut g);
    let floor = g.rent.minimum_balance(0);
    let opening_rewards = members.rewards.map(|(key, _)| g.accounts[&key].clone());
    let opening_recipients = w.recipients.map(|k| g.accounts[&k].lamports);
    let opening_pool = AccountSharedData::from(g.accounts[&JITO_POOL].clone());
    assert_eq!(pool_ratio(&opening_pool), (1_000 * SOL, 1_000 * SOL, 0));
    let hist = 19 * SOL;
    let gross = if partial { 10 * SOL } else { 5 * SOL };
    let hwm = hist - gross;
    let initial_cfg = &mut g.accounts.get_mut(&target(0)).unwrap().data;
    let mut c = Config::read(&account(PROGRAM, 0, initial_cfg.clone()));
    c.n[1] = hwm;
    c.n[9] = hwm;
    *initial_cfg = c.bytes();
    // Operational funding is separate from principal, pending and prior earned KIF.
    g.accounts.get_mut(&target(11)).unwrap().lamports += 50_000_000;
    let mut inner_metas = base(&[1]);
    inner_metas.retain(|m| m.pubkey != key(204));
    inner_metas.extend(
        [
            sysvar::clock::id(),
            PROGRAM,
            program_data(PROGRAM),
            w.roles[2].key,
            w.roles[3].key,
            w.roles[4].key,
            w.vault,
            sysvar::instructions::id(),
            target(2),
        ]
        .map(|k| meta(k, false, k == w.vault)),
    );
    inner_metas.extend(members.rewards.iter().map(|&(k, _)| meta(k, false, false)));
    if partial {
        inner_metas.extend([meta(STAKE, false, false), meta(source(1), false, false)]);
    }
    let alt = table(
        &mut g,
        inner_metas
            .iter()
            .map(|m| m.pubkey)
            .chain(
                [
                    members.replace_roles(prepare()),
                    members.replace_roles(initiate(0)),
                    members.replace_roles(initiate(1)),
                    members.replace_roles(settle(&w)),
                    members.replace_roles(integrate()),
                ]
                .iter()
                .flat_map(|ix| ix.accounts.iter().map(|m| m.pubkey)),
            )
            .collect(),
    );
    let name = if partial { "partial" } else { "funded" };
    let (b, _opening_forks) = local_bank(&g, &format!("recovery-{name}-preparation"));
    let mut n = 0;
    send(
        &b,
        &payer,
        None,
        &alt,
        members.replace_roles(prepare()),
        "prepare",
        &mut n,
    );
    let first = withdraw_leg(&b, &payer, &alt, &members, 0, &mut n);
    // Build a distinct incident genesis from real prepared and assigned receipts.
    // This test starts after a hypothetical first collection with 77 lamports of loss.
    let keys: Vec<_> = g.accounts.keys().cloned().collect();
    for k in keys {
        if let Some(a) = b.get_account(&k) {
            g.accounts.insert(k, a.into());
        }
    }
    let leg_stake = rd(&b, stake(0));
    let leg_meta = rd(&b, leg(0));
    let sr = u64at(leg_stake.data(), 4);
    let mr = leg_meta.lamports();
    let delegated = u64at(leg_stake.data(), 156);
    assert_eq!(first, delegated);
    assert_eq!(sr, g.rent.minimum_balance(200));
    assert_eq!(mr, g.rent.minimum_balance(LEG_SIZE));
    assert_eq!(leg_stake.lamports(), sr + delegated);
    let cash = delegated - LOSS;
    let r = &mut g.accounts.get_mut(&target(1)).unwrap().data;
    let assigned = u64at(r, 241);
    let target_units = u64at(r, 23 + 22 * 8);
    assert_eq!(assigned == target_units, !partial);
    let pending = u64at(r, 23 + 20 * 8);
    let escrow = pending + cash;
    assert_eq!(assigned, first);
    assert_eq!(pending, SOL / 10);
    assert_eq!(target_units + pending, value(gross, 8050, 10000));
    assert_eq!(b.get_balance(&target(9)), floor);
    assert_eq!(b.get_balance(&target(12)), floor + pending);
    assert_eq!(b.get_balance(&target(11)), floor + 50_000_000 - sr - mr);
    // V3 stores the frozen preparation, beneficiary and HWM fields in disjoint ranges.
    // This fixture has neither a prior completed round nor a swap receipt.
    assert_eq!(r[22], 0);
    assert_eq!(r[803], 0);
    let mut frozen = Sha256::new();
    frozen.update(b"PIV1-D111-FROZEN-V1");
    frozen.update(&r[9..10]);
    frozen.update(&r[14..22]);
    frozen.update(&r[23..241]);
    frozen.update(&r[369..699]);
    frozen.update(&r[803..804]);
    let frozen: [u8; 32] = frozen.finalize().into();
    r[11] = 4;
    r[12] = 1;
    for (i, v) in [
        (5, delegated),
        (6, sr + cash),
        (7, sr),
        (8, mr),
        (10, LOSS),
        (13, 1),
        (14, escrow),
    ] {
        round_cumulative(r, i, v);
    }
    assert_eq!(r[924], 0);
    r[924] = 1;
    put64(r, 925, 1);
    r[949..981].copy_from_slice(&frozen);
    g.accounts.get_mut(&target(12)).unwrap().lamports += cash;
    g.accounts.get_mut(&target(11)).unwrap().lamports += sr + mr;
    // The closed temporary accounts never enter the incident genesis.
    assert!(!g.accounts.contains_key(&stake(0)) && !g.accounts.contains_key(&leg(0)));
    let (mut bank, forks) = local_bank(&g, &format!("recovery-{name}-incident"));
    let prior = rd(&bank, target(1));
    let cfg = rd(&bank, target(0));
    let mut args = vec![VAULT_INDEX];
    append(&mut args, 0);
    append(&mut args, 1);
    args.extend(frozen);
    for v in [LOSS, 1, 1, assigned, escrow] {
        append(&mut args, v);
    }
    args.push(u8::from(partial));
    args.extend(u32::from(partial).to_le_bytes());
    let ix = piv(b"PIV1RR01", &args, inner_metas);
    let intent: [u8; 32] = Sha256::digest(&ix.data).into();
    let tracked: Vec<_> = (9..16)
        .map(target)
        .chain([
            target(0),
            target(2),
            JITO_POOL,
            JITO_MINT,
            key(201),
            key(202),
            key(203),
            source(0),
            source(1),
            leg(0),
            stake(0),
            leg(1),
            stake(1),
        ])
        .chain(w.recipients)
        .chain(members.rewards.iter().map(|r| r.0))
        .collect();
    let initial: Vec<_> = tracked.iter().map(|k| bank.get_account(k)).collect();
    let cu = signed_recovery(&bank, &w, &members, &payer, &alt, ix, &mut n);
    assert_eq!(
        tracked
            .iter()
            .map(|k| bank.get_account(k))
            .collect::<Vec<_>>(),
        initial
    );
    assert_eq!(rd(&bank, target(0)), cfg);
    let after = rd(&bank, target(1));
    let mut expected = prior.data().to_vec();
    expected[11] = if partial { 1 } else { 2 };
    put64(&mut expected, 933, 1);
    put64(&mut expected, 941, LOSS);
    expected[981..1013].copy_from_slice(w.roles[2].key.as_ref());
    put64(&mut expected, 1013, PROPOSAL_INDEX);
    expected[1021..1053].copy_from_slice(&intent);
    put64(&mut expected, 1053, bank.clock().unix_timestamp as u64);
    assert_eq!(after.data(), &expected);
    let economic = |bank: &Bank| {
        tracked
            .iter()
            .copied()
            .chain([target(1)])
            .map(|k| bank.get_account(&k))
            .collect::<Vec<_>>()
    };
    let operating = floor + 50_000_000;
    assert_eq!(bank.get_balance(&target(11)), operating);
    assert_eq!(bank.get_balance(&target(12)), floor + escrow);
    let mut early = Vec::new();
    let mut second = 0;
    if partial {
        second = withdraw_leg(&bank, &payer, &alt, &members, 1, &mut n);
        assert_eq!(second, target_units - assigned);
        assert_eq!(second, 2_950_000_000);
        assert_eq!(bank.get_balance(&target(11)), operating - sr - mr);
        assert_eq!(bank.get_balance(&target(12)), floor + escrow);
        let pending_leg = rd(&bank, target(1));
        assert_eq!(u64at(pending_leg.data(), 241), target_units);
        assert_eq!(u64at(pending_leg.data(), 241 + 10 * 8), LOSS);
        // A resumed WithdrawalActive leg must use ordinary FL01. A valid
        // RC01 must reach its lifecycle check and leave the live leg intact.
        assert_eq!(pending_leg.data()[11], 1);
        let before = economic(&bank);
        let mut collection = members.replace_roles(finalize(1));
        collection.data[..8].copy_from_slice(b"PIV1RC01");
        send_checked(
            &bank,
            &payer,
            None,
            &alt,
            collection,
            "RC01-outside-recovery",
            &mut n,
            Some(6034),
        );
        assert!(before == economic(&bank));
        let leader = SlotLeader {
            id: key(246),
            vote_address: key(247),
        };
        let start = bank.epoch();
        // Advance the actual stake history. Each child must refresh its SPL
        // validator list and pool before a genuine Stake collection attempt.
        for epoch in start + 1..=start + FINALIZATION_EPOCH_BOUND {
            let slot = bank.epoch_schedule().get_first_slot_in_epoch(epoch);
            let warped = Bank::warp_from_parent(bank, leader, slot);
            let warped = forks
                .write()
                .unwrap()
                .insert(warped)
                .clone_without_scheduler();
            bank = Bank::new_from_parent_with_bank_forks(&forks, warped, leader, slot + 1);
            assert_eq!(bank.epoch(), epoch);
            let update = step(
                &bank,
                &payer,
                &alt,
                &mut n,
                "recovery_pool_refresh",
                vec![update_validators(), update_pool()],
            );
            assert_eq!(update.status, Ok(()));
            assert_eq!(pool_ratio(&rd(&bank, JITO_POOL)).2, epoch);
            let before = economic(&bank);
            let result = step(
                &bank,
                &payer,
                &alt,
                &mut n,
                "recovery_collect",
                vec![members.replace_roles(finalize(1))],
            );
            let logs = result.log_messages.unwrap();
            if result.status.is_ok() {
                assert!(logs.contains(&format!("Program {STAKE} success")));
                break;
            }
            assert_eq!(
                result.status,
                Err(TransactionError::InstructionError(
                    3,
                    InstructionError::InsufficientFunds
                ))
            );
            assert!(logs
                .iter()
                .any(|line| line.starts_with(&format!("Program {STAKE} failed:"))));
            assert!(before == economic(&bank));
            early.push(epoch);
        }
        assert!(!early.is_empty(), "expected an early Stake refusal");
        assert!(bank.get_account(&stake(1)).is_none() && bank.get_account(&leg(1)).is_none());
    }
    let count = if partial { 2 } else { 1 };
    let net = pending + first + second - LOSS;
    let funded = rd(&bank, target(1));
    assert_eq!(funded.data()[11], 2);
    assert_eq!(&funded.data()[369..699], &prior.data()[369..699]);
    assert_eq!(&funded.data()[924..], &after.data()[924..]);
    for (i, expected) in [
        target_units,
        0,
        target_units,
        target_units,
        target_units,
        target_units,
        target_units + count * sr - LOSS,
        count * sr,
        count * mr,
        0,
        LOSS,
        count,
        count,
        count,
        net,
        net + LOSS,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(u64at(funded.data(), 241 + i * 8), expected, "counter {i}");
    }
    assert_eq!(bank.get_balance(&target(11)), operating);
    assert_eq!(bank.get_balance(&target(12)), floor + net);
    assert_eq!(
        w.recipients.map(|k| bank.get_balance(&k)),
        opening_recipients
    );
    let cfg_before = Config::read(&cfg);
    let h = value(net, 5900, 8050);
    let t = value(net, 1950, 8050);
    let k = value(net, 200, 8050);
    let dust = net - h - t - k;
    let compound = value(gross, 1950, 10000);
    assert_eq!(gross, h + t + k + dust + compound + LOSS);
    send(
        &bank,
        &payer,
        None,
        &alt,
        members.replace_roles(settle(&w)),
        "settle",
        &mut n,
    );
    assert_eq!(rd(&bank, target(1)).data()[11], 3);
    assert_eq!(
        w.recipients.map(|key| bank.get_balance(&key)),
        [opening_recipients[0] + h, opening_recipients[1] + t]
    );
    assert_eq!(bank.get_balance(&target(12)), floor + dust);
    assert_eq!(bank.get_balance(&target(10)), floor);
    let settled = economic(&bank);
    send_checked(
        &bank,
        &payer,
        None,
        &alt,
        members.replace_roles(settle(&w)),
        "replay_settle",
        &mut n,
        Some(6063),
    );
    assert!(settled == economic(&bank));

    send(
        &bank,
        &payer,
        None,
        &alt,
        members.replace_roles(integrate()),
        "integrate",
        &mut n,
    );
    let final_cfg = Config::read(&rd(&bank, target(0)));
    let mut expected = cfg_before.clone();
    expected.n = [
        1,
        hwm + compound + dust + pending,
        hist - target_units,
        dust,
        0,
        0,
        0,
        cfg_before.n[7] + k,
        0,
        hwm + pending,
        gross,
        h,
        t,
        cfg_before.n[7] + k,
        0,
        compound,
        dust,
        0,
        0,
    ];
    assert_eq!(final_cfg, expected);
    assert_eq!(units(&rd(&bank, target(14))), final_cfg.n[2]);
    assert_eq!(units(&rd(&bank, target(15))), 0);
    assert_eq!(cfg_before.n[7], 1_234);
    for ((id, _), mut reward) in members.rewards.iter().zip(opening_rewards) {
        if *id == members.rewards[0].0 {
            for at in [60, 68] {
                put64(&mut reward.data, at, cfg_before.n[7] + k);
            }
        }
        assert_eq!(rd(&bank, *id), AccountSharedData::from(reward));
    }
    for (i, total) in [
        floor,
        floor + dust,
        operating,
        floor,
        floor + final_cfg.n[7],
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(bank.get_balance(&target(i + 9)), total);
    }
    let idle = rd(&bank, target(1));
    assert_eq!(idle.data()[11], 0);
    assert_eq!(idle.data()[22], 1);
    let summary = [
        0,
        bank.clock().unix_timestamp as u64,
        gross,
        net - dust,
        pending,
        final_cfg.n[1],
        target_units,
        count,
        0,
        k,
        0,
    ];
    for (i, expected) in summary.into_iter().enumerate() {
        assert_eq!(u64at(idle.data(), 23 + i * 8), expected, "summary {i}");
    }
    // V3 retains the original incident and exact signed authority in history.
    let mut history = vec![0, 1];
    for v in [0, LOSS, 1] {
        append(&mut history, v);
    }
    history.push(1);
    history.extend(w.roles[2].key.as_ref());
    append(&mut history, PROPOSAL_INDEX);
    history.extend(intent);
    history.extend(frozen);
    history.extend(&after.data()[1053..1061]);
    history.resize(1199 - 924, 0);
    assert_eq!(&idle.data()[924..], &history);
    let integrated = economic(&bank);
    send_checked(
        &bank,
        &payer,
        None,
        &alt,
        members.replace_roles(integrate()),
        "replay_integrate",
        &mut n,
        Some(6034),
    );
    assert!(integrated == economic(&bank));

    let (total, supply, _) = pool_ratio(&rd(&bank, JITO_POOL));
    assert_eq!(
        (total, supply),
        (1_000 * SOL - target_units, 1_000 * SOL - target_units)
    );
    let book = value(final_cfg.n[2], total, supply) + dust;
    assert_eq!(book, final_cfg.n[1]);
    assert_eq!(dust, 1);
    // SP02 was introduced after the archive. Every candidate must execute it.
    let place = env::var_os("PIV1_CANDIDATE_SHA256").is_some();
    if place {
        place_copy(&bank, &payer, &alt, &mut n, dust);
        let mut placed = final_cfg.clone();
        placed.n[2] += dust;
        placed.n[3] = 0;
        assert_eq!(Config::read(&rd(&bank, target(0))), placed);
        assert_eq!(rd(&bank, target(1)), idle);
        let (t, s, _) = pool_ratio(&rd(&bank, JITO_POOL));
        assert_eq!(value(placed.n[2], t, s), book);
    }
    emit(
        json!({"kind":"grant_recovery_settlement","net":net,"htfp":h,"team":t,"kif":k,
        "compound":compound,"dust":dust,"contribution":pending,"hwm_after":final_cfg.n[1],
        "target":target_units,"assigned_legs":count,"first_delegation":first,"first_synthetic_cash":cash,
        "synthetic_loss":LOSS,"second_collected":second,"early_refusal_epochs":early,"final_epoch":bank.epoch(),
        "stake_rent_restored":sr*count,"metadata_rent_restored":mr*count,"operational":operating-floor,
        "storage_rent_each":floor,"prior_kif":cfg_before.n[7],"liability":final_cfg.n[7],"carry":final_cfg.n[8],
        "contributions":final_cfg.n[9],"verified_book":book,"before_placement_units":final_cfg.n[2],
        "sp02":place,"next_sequence":final_cfg.n[0],"settlement_replay":6063,"integration_replay":6034,
        "phase":"Idle"}),
    );
    emit(
        json!({"kind":"grant_recovery","destination":if partial{"WithdrawalActive"}else{"EscrowFunded"},"synthetic_loss":LOSS,
        "assigned":assigned,"fixed_target":target_units,"pending":pending,"escrow":escrow,"prior_hwm":hwm,"stake_rent":sr,"metadata_rent":mr,
        "execute_cu":cu,"confirmed_votes":4,"members":6,"threshold":4,
        "guardian_public_keys":members.keys.iter().map(|member|member.pubkey().to_string()).collect::<Vec<_>>(),
        "approved_by":members.keys[..4].iter().map(|member|member.pubkey().to_string()).collect::<Vec<_>>(),
        "action_sha256":format!("{:x}",Sha256::digest(piv(b"PIV1RR01",&args,vec![]).data)),
        "continuation":"idle","program_elf":env::var("PIV_LIFECYCLE_PIV_SHA256").unwrap(),"squads_elf":SQUADS_ELF}),
    );
}

#[test]
fn genuine_squads_resumes_both_incidents() {
    let expected = env::var("PIV1_CANDIDATE_SHA256").unwrap_or_else(|_| ELF.to_owned());
    assert_eq!(env::var("PIV_LIFECYCLE_PIV_SHA256").unwrap(), expected);
    assert_eq!(env::var("PIV_LIFECYCLE_CALLER_SHA256").unwrap(), SQUADS_ELF);
    scenario(false);
    scenario(true);
}

// One synthetic, fully backed V2/V3 ledger. All subsequent economic changes
// are signed local transactions. Only the local Clock is advanced by hand.
#[test]
fn retry_and_guardian_periods() {
    const FIRST: u64 = 4_320_000;
    const SECOND: u64 = 5_184_000;
    const THIRD: u64 = 7_776_000;
    let payer = Keypair::new();
    let members = Members::new();
    let (w, mut g, _) =
        super::direct_reserve::seeded_world(&payer, &Keypair::new(), 1_500_000_000, false, 10);
    members.initialize(&w, &mut g);
    // Stress the delayed path using a synthetic 1/2 stake withdrawal fee.
    // The 1.5 SOL target then redeems less than the runtime minimum of 1 SOL.
    let pool = &mut g.accounts.get_mut(&JITO_POOL).unwrap().data;
    assert_eq!((u64at(pool, 365), u64at(pool, 373)), (1, 0));
    put64(pool, 365, 2);
    put64(pool, 373, 1);
    g.accounts.get_mut(&target(11)).unwrap().lamports += 10_000_000;
    let alt = table(
        &mut g,
        [prepare(), cycle_prepare(), settle(&w), integrate()]
            .into_iter()
            .flat_map(|ix| members.replace_roles(ix).accounts)
            .map(|m| m.pubkey)
            .collect(),
    );
    let (bank, _forks) = local_bank(&g, "periods");
    let clock = |ts: u64| {
        let mut c = bank.clock();
        c.unix_timestamp = ts.try_into().unwrap();
        bank.set_sysvar_for_tests(&c);
    };
    let config = || Config::read(&rd(&bank, target(0)));
    let mut nonce = 0;
    let mut call = |label, ix, member, error| {
        send_checked(
            &bank,
            &payer,
            member,
            &alt,
            members.replace_roles(ix),
            label,
            &mut nonce,
            error,
        );
    };
    let mut expected = config();
    assert_eq!((expected.n[7], expected.n[8]), (1_234, 0));
    let economic = || {
        (1..16)
            .filter(|i| !(3..9).contains(i))
            .map(target)
            .chain(members.rewards.map(|r| r.0))
            .chain(w.recipients)
            .chain([JITO_POOL, JITO_MINT, key(202), key(203), source(0)])
            .map(|k| rd(&bank, k))
            .collect::<Vec<_>>()
    };
    let original = economic();
    for (time, error) in [
        (FIRST - 86_400, None),
        (FIRST - 1, Some(6039)),
        (FIRST, None),
    ] {
        clock(time);
        call("technical-insufficiency", prepare(), None, error);
        if error.is_none() {
            expected.insufficient = Some(time);
        }
        assert_eq!(config(), expected);
        assert!(original == economic());
    }
    // A genuine deposit makes a liquid preparation viable immediately, even
    // at the timestamp of the most recent technical insufficiency record.
    for (period, ts) in [(1, FIRST), (2, SECOND), (3, THIRD)] {
        let mut ds = deposit_sol(if period == 1 {
            1_500_000_000
        } else {
            20_000_000
        });
        ds.accounts[4].pubkey = payer.pubkey();
        call("voluntary-pending", ds, None, None);
        if period > 1 {
            call(
                "period-local-backing",
                solana_system_interface::instruction::transfer(&payer.pubkey(), &key(202), SOL),
                None,
                None,
            );
            call("period-update-pool", update_pool(), None, None);
        }
        if period == 2 {
            clock(ts - 1);
            let before = (config(), economic());
            call("ten-days-minus-one", cycle_prepare(), None, Some(6038));
            assert!(before == (config(), economic()));
        }
        clock(ts);
        if period == 3 {
            for i in 0..3 {
                let mut hb = cycle_heartbeat(&w, i);
                let signer = &members.keys[5 - i as usize];
                if i == 0 {
                    hb.accounts[9].pubkey = members.keys[0].pubkey();
                    let before = economic();
                    call(
                        "wrong-guardian",
                        hb.clone(),
                        Some(&members.keys[0]),
                        Some(6067),
                    );
                    assert!(before == economic());
                }
                hb.accounts[9].pubkey = signer.pubkey();
                call("signed-heartbeat", hb, Some(signer), None);
            }
        }
        let prior = config();
        let gross = if period == 1 { 2 * SOL } else { 19_000_000 };
        let pool = prior.n[8] + gross / 50;
        let compound = if period < 3 { pool / 2 } else { 0 };
        let award = if period == 3 { pool / 3 } else { 0 };
        let carry = pool - compound - 3 * award;
        for (name, ix) in [
            ("PD01", cycle_prepare()),
            ("SD01", settle(&w)),
            ("IP01", integrate()),
        ] {
            call(name, ix, None, None);
        }
        let current = config();
        assert_eq!(current.prepared, Some(ts));
        assert_eq!(current.insufficient, Some(FIRST));
        assert_eq!(current.n[10] - prior.n[10], gross);
        assert_eq!(
            current.n[1] - prior.n[1],
            prior.n[5] + value(gross, 1950, 10_000) + compound
        );
        assert_eq!(current.n[17] - prior.n[17], compound);
        assert_eq!(current.n[7], 1_234 + 3 * award);
        assert_eq!(current.n[8], carry);
        assert_eq!(
            bank.get_balance(&target(13)),
            g.rent.minimum_balance(0) + current.n[7] + carry
        );
        assert_eq!(rd(&bank, target(1)).data()[11], 0);
        for (i, (reward, _)) in members.rewards.iter().enumerate() {
            let claim = if i == 0 { 1_234 } else { 0 } + if i < 3 { award } else { 0 };
            let account = rd(&bank, *reward);
            assert_eq!([60, 68].map(|at| u64at(account.data(), at)), [claim; 2]);
        }
        emit(
            json!({"kind":"kif_period","synthetic_clock":true,"period":period,
            "timestamp":ts,"active":if period==3 {3} else {0},"prior_claim":1234,
            "net_kif":gross/50,"prior_carry":prior.n[8],"compound":compound,
            "per_guardian":award,"liability":current.n[7],"carry":carry,"hwm":current.n[1]}),
        );
    }
}
