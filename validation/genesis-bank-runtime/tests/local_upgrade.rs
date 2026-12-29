//! Isolated Loader v3 rehearsal with authenticated ELF bytes and a seeded,
//! uploaded Vault-owned Buffer. The December copy retains the public Vault 0
//! PDA. Member signing keys, votes and slots are local to this Bank.
use super::*;
use grant_recovery::{approve_action, local_bank, send, Members};
use solana_keypair::Keypair;
use solana_loader_v3_interface::instruction as loader_ix;
use solana_message::AddressLookupTableAccount;
use solana_runtime::bank_forks::BankForks;
use solana_signer::Signer;
use std::sync::{Arc, RwLock};

const NOVEMBER: &str = "aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279";
pub(crate) const DECEMBER: &str =
    "32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d";
pub(crate) const VAULT_ZERO: Pubkey =
    Pubkey::from_str_const("7h92e5jpcFZSTqtpyUJzKMfA5jVkG6scaMk7dUKXSsbJ");
const HEADER: usize = UpgradeableLoaderState::size_of_programdata_metadata();
const SIMD_0431: Pubkey = Pubkey::from_str_const("YbbRLkvenrocjGPGyoQE4wjnvYzTgfsk38NFmcYK7a5");

fn check_image(bank: &Bank, vault: Pubkey, slot: u64, capacity: usize, elf: &[u8]) {
    let pd = program_data(PROGRAM);
    let account = bank.get_account(&pd).unwrap();
    assert_eq!(account.owner(), &bpf_loader_upgradeable::id());
    assert!(!account.executable());
    let data = account.data();
    assert_eq!(data.len(), HEADER + capacity);
    let header = bincode::serialize(&UpgradeableLoaderState::ProgramData {
        slot,
        upgrade_authority_address: Some(vault),
    })
    .unwrap();
    assert_eq!(&data[..HEADER], header);
    assert!(&data[HEADER..HEADER + elf.len()] == elf);
    assert!(data[HEADER + elf.len()..].iter().all(|&b| b == 0));
    assert_eq!(
        account.lamports(),
        bank.rent_collector().rent.minimum_balance(data.len())
    );
}

pub(crate) fn upgrade(
    w: &World,
    mut g: GenesisConfig,
    payer: &Keypair,
) -> (Arc<Bank>, Arc<RwLock<BankForks>>) {
    let pd = program_data(PROGRAM);
    let candidate = g.accounts[&pd].data[HEADER..].to_vec();
    let digest = hex(&Sha256::digest(&candidate));
    assert_ne!(digest, NOVEMBER);
    assert_eq!(digest, env::var("PIV1_CANDIDATE_SHA256").unwrap());
    loader(&mut g, "LEGACY", PROGRAM, Some(w.vault));
    let legacy = g.accounts[&pd].data[HEADER..].to_vec();
    let original = hex(&Sha256::digest(&legacy));
    let capacity_before = match original.as_str() {
        NOVEMBER => {
            assert_eq!(digest, DECEMBER);
            891_816
        }
        DECEMBER => {
            assert_eq!(w.vault, VAULT_ZERO);
            916_744
        }
        _ => panic!("unsupported pre-upgrade image"),
    };
    assert_ne!(digest, original);
    assert_eq!(legacy.len(), capacity_before);
    let members = Members::new();
    members.multisig(w, &mut g);
    if original == DECEMBER {
        // Preserve the copied transaction index, threshold, timelock and
        // permissions. Only the six Squads member keys are disposable.
        let data = &mut g.accounts.get_mut(&w.roles[2].key).unwrap().data;
        put64(data, 78, 4);
        assert_eq!(&data[..100], &w.roles[2].data[..100]);
        for i in 0..6 {
            assert_eq!(data[132 + i * 33], 7);
        }
    }
    for member in &members.keys {
        assert!(g
            .accounts
            .insert(
                member.pubkey(),
                account(system_program::id(), SOL, vec![]).into()
            )
            .is_none());
    }
    let payer_key = payer.pubkey();
    let buffer = Keypair::new().pubkey();
    let mut bytes = bincode::serialize(&UpgradeableLoaderState::Buffer {
        authority_address: Some(w.vault),
    })
    .unwrap();
    assert_eq!(
        bytes.len(),
        UpgradeableLoaderState::size_of_buffer_metadata()
    );
    bytes.extend(&candidate);
    let buffer_rent = g.rent.minimum_balance(bytes.len());
    let opening = g.accounts[&payer_key].lamports;
    g.accounts.get_mut(&payer_key).unwrap().lamports = opening.checked_sub(buffer_rent).unwrap();
    assert!(g
        .accounts
        .insert(
            buffer,
            account(bpf_loader_upgradeable::id(), buffer_rent, bytes).into()
        )
        .is_none());

    // Exercise the stricter minimum extension on the pinned local runtime.
    solana_runtime::genesis_utils::activate_feature(&mut g, SIMD_0431);
    let (first, forks) = local_bank(&g, "loader-upgrade");
    assert!(first.feature_set.is_active(&SIMD_0431));
    let initial_vault = first.get_account(&w.vault);
    let mut membership = first.get_account(&w.roles[2].key).unwrap();
    let program = first.get_account(&PROGRAM).unwrap();
    assert!(program.executable());
    assert_eq!(program.owner(), &bpf_loader_upgradeable::id());
    assert_eq!(
        program.data(),
        bincode::serialize(&UpgradeableLoaderState::Program {
            programdata_address: pd
        })
        .unwrap()
    );
    check_image(&first, w.vault, 0, capacity_before, &legacy);
    let growth = candidate.len().saturating_sub(capacity_before);
    let extension = if growth == 0 {
        0
    } else {
        u32::try_from(growth)
            .unwrap()
            .max(loader_ix::MINIMUM_EXTEND_PROGRAM_BYTES)
    };
    let capacity = capacity_before + extension as usize;
    let rent_delta = g.rent.minimum_balance(HEADER + capacity) - first.get_balance(&pd);
    let alt = AddressLookupTableAccount {
        key: key(236),
        addresses: vec![],
    };
    let mut nonce = 0;
    let mut fees = 0;
    if extension != 0 {
        // Agave 4.2 Loader v3 ExtendProgram requires the funding signature.
        // Its upgrade instruction separately requires the Vault PDA signature.
        send(
            &first,
            payer,
            None,
            &alt,
            loader_ix::extend_program(&PROGRAM, Some(&payer_key), extension),
            "loader-extension",
            &mut nonce,
        );
        fees += 5_000;
        check_image(&first, w.vault, 1, capacity, &legacy);
    }
    assert_eq!(
        first.get_balance(&payer_key),
        opening - buffer_rent - rent_delta - fees
    );
    let leader = SlotLeader {
        id: key(246),
        vote_address: key(247),
    };
    // Loader v3 refuses an upgrade in the same slot as an extension.
    let later = Bank::new_from_parent_with_bank_forks(&forks, first, leader, 2);
    let action = approve_action(
        &later,
        w,
        &members,
        payer,
        &alt,
        loader_ix::upgrade(&PROGRAM, &buffer, &w.vault, &payer_key),
        &mut nonce,
    );
    let tx = w.roles[4].key;
    let proposal = w.roles[3].key;
    let approved = later.get_account(&tx).unwrap();
    let retained = approved.lamports() + later.get_balance(&proposal);
    let before = later.get_balance(&payer_key);
    let cu = send(
        &later,
        payer,
        Some(&members.keys[0]),
        &alt,
        action,
        "loader-upgrade",
        &mut nonce,
    );
    fees += 7 * 10_000; // Transaction creation, proposal, four approvals, execution.
    assert_eq!(later.get_account(&proposal).unwrap().data()[48], 5);
    assert_eq!(later.get_account(&tx).unwrap(), approved);
    assert!(later.get_account(&buffer).is_none());
    assert_eq!(later.get_balance(&payer_key), before - 10_000 + buffer_rent);
    assert_eq!(
        opening - later.get_balance(&payer_key),
        rent_delta + fees + retained
    );
    check_image(&later, w.vault, 2, capacity, &candidate);

    // Advance one more slot before any PIV1 invocation.
    let active = Bank::new_from_parent_with_bank_forks(&forks, later, leader, 3);
    check_image(&active, w.vault, 2, capacity, &candidate);
    assert_eq!(active.get_account(&PROGRAM).unwrap(), program);
    let installed = active.get_account(&pd).unwrap();
    let index = if original == DECEMBER { 5 } else { 19 };
    let mut data = membership.data().to_vec();
    put64(&mut data, 78, index);
    membership.set_data_from_slice(&data);
    assert_eq!(active.get_account(&w.roles[2].key), Some(membership));
    assert_eq!(active.get_account(&w.vault), initial_vault);
    emit(
        json!({"kind":"local_governed_upgrade","legacy_sha256":original,
        "installed_body_sha256":hex(&Sha256::digest(&installed.data()[HEADER..])),
        "trailing_zero_bytes":capacity-candidate.len(),"authority":w.vault.to_string(),
        "multisig":w.roles[2].key.to_string(),"transaction_index":index,
        "candidate_sha256":digest,"candidate_bytes":candidate.len(),"extension_bytes":extension,
        "programdata_rent_delta":rent_delta,"new_capacity":capacity,"seeded_buffer_rent_refunded":buffer_rent,
        "retained_squads_rent":retained,"fees_excluding_upload":fees,"upgrade_cu":cu,
        "confirmed_votes":4,"upgrade_slot":2,"activation_slot":active.slot(),
        "synthetic_governance":true,"same_program_and_vault":true}),
    );
    (active, forks)
}
