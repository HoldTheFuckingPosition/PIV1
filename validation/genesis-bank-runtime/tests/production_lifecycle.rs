//! Real production ELF and real Token/pool/Stake execution through local Bank.
//! Unsigned entry, synthetic external genesis/governance; no live deployment.
#[cfg(feature = "strict-reserve-fixture")]
mod direct_reserve;
#[cfg(feature = "strict-reserve-sbpfv3")]
mod grant_recovery;
#[cfg(feature = "strict-reserve-sbpfv3")]
mod fresh_genesis;
#[cfg(feature = "strict-reserve-sbpfv3")]
mod local_upgrade;
mod lifecycle_fixture;
use lifecycle_fixture::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use solana_account::{AccountSharedData,ReadableAccount,WritableAccount};
use solana_compute_budget_interface::ComputeBudgetInstruction;
use solana_genesis_config::GenesisConfig;
use solana_instruction::Instruction;
use solana_instruction_error::InstructionError;
use solana_loader_v3_interface::state::UpgradeableLoaderState;
use solana_message::Message;
use solana_pubkey::Pubkey;
use solana_runtime::bank::{Bank,BankTestConfig,SlotLeader};
use solana_sdk_ids::{bpf_loader_upgradeable,system_program,sysvar};
use solana_svm::{transaction_commit_result::TransactionCommitResult,transaction_processor::ExecutionRecordingConfig};
use solana_transaction::Transaction;
use solana_transaction_error::TransactionError;
use std::{collections::BTreeMap,env,fs,num::NonZeroUsize,path::Path};
type Accounts=BTreeMap<Pubkey,AccountSharedData>;

// New bounded hybrid test helpers reuse this pinned Bank, loaders and literal
// fixture. They deliberately avoid dumping cloned executable bodies per step.
fn hybrid_commit(bank:&Bank,name:&str,ixs:Vec<Instruction>,alt:&solana_message::AddressLookupTableAccount,nonce:&mut u32)
    ->solana_svm::transaction_commit_result::CommittedTransaction {
    use solana_message::{v0,VersionedMessage};
    use solana_transaction::versioned::VersionedTransaction;
    let mut instructions=vec![ComputeBudgetInstruction::set_compute_unit_limit(LIMIT-*nonce),
        ComputeBudgetInstruction::request_heap_frame(HEAP),ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(8*1024*1024)];
    *nonce+=1;instructions.extend(ixs);
    let m=v0::Message::try_compile(&key(242),&instructions,&[alt.clone()],bank.last_blockhash()).unwrap();
    let lock_count=m.account_keys.len()+m.address_table_lookups.iter().map(|l|l.writable_indexes.len()+l.readonly_indexes.len()).sum::<usize>();
    assert!(lock_count<=64);
    let message=VersionedMessage::V0(m);let signatures=vec![Default::default();message.header().num_required_signatures as usize];
    let tx=VersionedTransaction{signatures,message};let wire=bincode::serialize(&tx).unwrap();assert!(wire.len()<=1232);
    let batch=bank.prepare_entry_batch(vec![tx.into()]).unwrap();
    let(mut results,_)=bank.load_execute_and_commit_transactions(&batch,ExecutionRecordingConfig::new_single_setting(true),&mut Default::default(),Some(512*1024));
    assert_eq!(results.len(),1);let result=results.remove(0).expect("local transaction admitted");drop(batch);
    let max_depth=result.inner_instructions.as_ref().unwrap().iter().flat_map(|l|l.iter()).map(|i|i.stack_height).max().unwrap_or(1);
    emit(json!({"kind":"hybrid_transaction","case":name,"status":format!("{:?}",result.status),"compute_units":result.executed_units,
        "heap_budget_bytes":HEAP,"heap_actual_peak_bytes":null,"maximum_observed_stack_height":max_depth,
        "packet_bytes":wire.len(),"locked_accounts":lock_count,"loaded_account_bytes":result.loaded_account_stats.loaded_accounts_data_size,
        "fee":result.fee_details.total_fee(),"logs":result.log_messages,"unsigned_local_only":true}));
    result
}
fn hybrid_piv_events(logs:&[String])->Vec<String>{
    let mut stack:Vec<&str>=Vec::new();let mut events=Vec::new();
    for line in logs {
        if let Some(rest)=line.strip_prefix("Program ") {
            if let Some((program,_))=rest.split_once(" invoke ["){stack.push(program);}
            else if let Some((program,status))=rest.split_once(' ') {
                if status=="success"||status.starts_with("failed:") {
                    assert_eq!(stack.pop(),Some(program));
                }
            }
        }
        if stack.last().copied()==Some(PROGRAM.to_string().as_str())&&line.starts_with("Program data: "){events.push(line.clone());}
    }
    assert!(stack.is_empty());events
}

#[test]
#[ignore = "Historical JS01 qualification requires the pre-reserve ELF and archived market fixture"]
fn hybrid_authentic_jupiter_manifest_local_lifecycle(){
    use solana_sdk_ids::address_lookup_table;
    use solana_message::AddressLookupTableAccount;
    const JUP:Pubkey=Pubkey::from_str_const("JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4");
    const MANIFEST:Pubkey=Pubkey::from_str_const("MNFSTqtC93rEfYHB6hF82sKdZpUDFWkViLByLd1k1Ms");
    const WSOL:Pubkey=Pubkey::from_str_const("So11111111111111111111111111111111111111112");
    const MARKET:Pubkey=Pubkey::from_str_const("7ecvmhGKVcK4SgxeGQJG6yVwVAhbQxLrBuaMoUmpRZ6i");
    let raw=fs::read(env::var("PIV_HYBRID_MARKET_PATH").unwrap()).unwrap();assert!(raw.len()<256*1024);
    assert_eq!(format!("{:x}",Sha256::digest(&raw)),env::var("PIV_HYBRID_MARKET_SHA256").unwrap());
    let fixture:Value=serde_json::from_slice(&raw).unwrap();assert_eq!(fixture["schema"],"piv1-hybrid-cloned-market-local-fixture-v1");
    let decode=|s:&str|s.as_bytes().chunks_exact(2).map(|b|u8::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect::<Vec<_>>();
    let base_vault=Pubkey::find_program_address(&[b"vault",MARKET.as_ref(),JITO_MINT.as_ref()],&MANIFEST).0;
    let quote_vault=Pubkey::find_program_address(&[b"vault",MARKET.as_ref(),WSOL.as_ref()],&MANIFEST).0;
    let global=Pubkey::find_program_address(&[b"global",WSOL.as_ref()],&MANIFEST).0;
    let global_vault=Pubkey::find_program_address(&[b"global-vault",WSOL.as_ref()],&MANIFEST).0;
    let event=Pubkey::find_program_address(&[b"__event_authority"],&JUP).0;
    let derive=|seed:&[u8]|Pubkey::find_program_address(&[seed,&0_u64.to_le_bytes()],&PROGRAM).0;
    let swap_authority=derive(b"swap-authority");let input=derive(b"swap-jito");let output=derive(b"swap-wsol");
    let mut swap=base(&[0,1,2,3,4,5,7]);swap.push(meta(target(2),false,false));
    for i in 3..9{swap.push(meta(target(i),false,false));}swap.push(meta(sysvar::clock::id(),false,false));
    for(k,writable)in [(swap_authority,true),(input,true),(output,true),(WSOL,false),(JUP,false),(event,false),(MANIFEST,false),
        (MARKET,true),(base_vault,true),(quote_vault,true),(global,true),(global_vault,true)]{swap.push(meta(k,writable,false));}
    assert_eq!(swap.len(),39);let swap_ix=piv(b"PIV1JS01",&[],swap);
    let alt_key=Pubkey::find_program_address(&[b"hybrid-local-alt"],&PROGRAM).0;
    // This ALT is local fixture state only, not a new public Testnet account.
    for ratio in [1_u64,2]{
        let(w,mut extras)=external_world();
        for row in fixture["accounts"].as_array().unwrap(){
            let k:Pubkey=row["address"].as_str().unwrap().parse().unwrap();let owner=row["owner"].as_str().unwrap().parse().unwrap();
            extras.push((k,account(owner,row["lamports"].as_u64().unwrap(),decode(row["dataHex"].as_str().unwrap()))));
        }
        let mut wsol=vec![0;82];wsol[44]=9;wsol[45]=1;
        extras.push((WSOL,account(TOKEN,(128+82)*6960,wsol)));
        let mut g=genesis(&w,extras);
        // Current captured market rent profile; older overfunded local program
        // accounts and native-token rent reserves remain valid and unchanged.
        g.rent.lamports_per_byte=5080;
        // The captured Manifest ELF header is SBPFv3. Enable its exact pinned
        // runtime capability in this explicit LOCAL fixture only; no public
        // Testnet availability/capability is inferred from this test.
        solana_runtime::genesis_utils::activate_feature(&mut g,Pubkey::from_str_const("5cC3foj77CWun58pC51ebHFUWavHWKarWyR5UUik7dnC"));
        // Reuse the independently encoded initialized state fixture. This is
        // not a genesis/governance qualification; only the new route is run.
        let initialized=w.state_bytes();
        for i in 0..16 {
            let data=if i<9{initialized[i].clone()}else if i<14{vec![]}else{w.token_bytes()};
            g.accounts.insert(target(i),account(World::target_owner(i),g.rent.minimum_balance(data.len()),data).into());
        }
        loader(&mut g,"JUPITER",JUP,None);loader(&mut g,"MANIFEST",MANIFEST,None);
        // Synthetic official-pool fixture, not mixed-cluster valuation. The
        // cloned AMM order book is executed locally; no API quote is consumed.
        let mut pool=AccountSharedData::from(g.accounts[&JITO_POOL].clone());let mut p=pool.data().to_vec();
        put64(&mut p,258,1000*SOL*ratio);put64(&mut p,603,1000*SOL*ratio);pool.set_data_from_slice(&p);g.accounts.insert(JITO_POOL,pool.into());
        let reserve=key(202);let mut reserve_a=AccountSharedData::from(g.accounts[&reserve].clone());reserve_a.set_lamports(reserve_a.lamports()+1000*SOL*(ratio-1));g.accounts.insert(reserve,reserve_a.into());
        // Capitalized opening position is fixture state, not a rerun of the
        // previously validated bootstrap. Only the new migration/swap/lifecycle
        // operations below are execution evidence.
        let mut opening=Config::read(&AccountSharedData::from(g.accounts[&target(0)].clone()));
        opening.n[1]=SOL+19*SOL*ratio;opening.n[2]=19*SOL;opening.n[3]=SOL;opening.n[9]=opening.n[1];
        g.accounts.insert(target(0),account(PROGRAM,g.rent.minimum_balance(1014),opening.bytes()).into());
        g.accounts.insert(target(10),account(system_program::id(),g.rent.minimum_balance(0)+SOL,vec![]).into());
        g.accounts.insert(target(14),account(TOKEN,g.rent.minimum_balance(165),token(authority(),19*SOL)).into());
        // Realistic retained Testnet validator-list allocation (730009bytes),
        // two initialized local entries, bounded unused capacity; hash it fully.
        let mut list=AccountSharedData::from(g.accounts[&key(201)].clone());let mut bytes=list.data().to_vec();
        bytes[1..5].copy_from_slice(&10_000_u32.to_le_bytes());bytes.resize(730009,0);list.set_data_from_slice(&bytes);list.set_lamports(g.rent.minimum_balance(bytes.len()));g.accounts.insert(key(201),list.into());
        let mut addresses=swap_ix.accounts.iter().map(|m|m.pubkey).collect::<Vec<_>>();
        addresses.extend(w.outer.accounts.iter().map(|m|m.pubkey));addresses.sort();addresses.dedup();
        let alt=AddressLookupTableAccount{key:alt_key,addresses};
        let mut alt_data=1_u32.to_le_bytes().to_vec();append(&mut alt_data,u64::MAX);append(&mut alt_data,0);
        alt_data.extend([0,0]);alt_data.extend([0;34]);assert_eq!(alt_data.len(),56);
        for k in &alt.addresses{alt_data.extend(k.as_ref());}
        g.accounts.insert(alt_key,account(address_lookup_table::id(),g.rent.minimum_balance(alt_data.len()),alt_data).into());
        let path=Path::new(&env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap()).join(format!("hybrid-{ratio}"));fs::create_dir_all(&path).unwrap();
        let leader=SlotLeader{id:key(246),vote_address:key(247)};
        let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path],Some(leader));let(root,forks)=root.wrap_with_bank_forks_for_tests();
        let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
        let mut clock=bank.clock();clock.slot=fixture["sourceSlot"].as_u64().unwrap();clock.unix_timestamp=1_000_000;bank.set_sysvar_for_tests(&clock);
        let migrate=piv(b"PIV1MR02",&[],[meta(target(0),false,false),meta(target(1),true,false),meta(target(9),false,false),
            meta(target(10),false,false),meta(target(11),true,false),meta(target(12),false,false),meta(target(13),false,false),
            meta(target(14),false,false),meta(target(15),false,false),meta(system_program::id(),false,false)].to_vec());
        let old_round=bank.get_account(&target(1)).unwrap();let old_config=bank.get_account(&target(0)).unwrap();
        assert_eq!(old_round.data().len(),891);
        let setup=vec![solana_system_interface::instruction::transfer(&key(220),&target(11),10_000_000),migrate.clone()];
        assert_eq!(hybrid_commit(&bank,"hybrid-local-migration",setup,&alt,&mut nonce).status,Ok(()));
        assert_eq!(bank.get_account(&target(0)).unwrap(),old_config,"migration preserves complete Config");
        assert_eq!(bank.get_account(&target(1)).unwrap().data().len(),924);assert_eq!(bank.get_account(&target(1)).unwrap().data()[8],2);
        assert_eq!(&bank.get_account(&target(1)).unwrap().data()[9..891],&old_round.data()[9..]);
        assert_eq!(hybrid_commit(&bank,"hybrid-local-migration-replay",vec![migrate],&alt,&mut nonce).status,
            Err(TransactionError::InstructionError(3,InstructionError::Custom(6034))));
        let yield_and_pending=vec![solana_system_interface::instruction::transfer(&key(220),&reserve,10*SOL*ratio),update_pool(),deposit_sol(50_000_000),
            solana_system_interface::instruction::transfer(&key(220),&input,g.rent.minimum_balance(0))];
        assert_eq!(hybrid_commit(&bank,"hybrid-local-yield-pending",yield_and_pending,&alt,&mut nonce).status,Ok(()));
        let keys=swap_ix.accounts.iter().map(|m|m.pubkey).chain([key(242)]).collect::<Vec<_>>();
        let capture=||keys.iter().map(|k|(*k,bank.get_account(k))).collect::<BTreeMap<_,_>>();
        if ratio==1 {
            let before=capture();
            let failed=hybrid_commit(&bank,"hybrid-authentic-late-atomic-rollback",vec![swap_ix.clone(),
                solana_system_interface::instruction::transfer(&key(220),&target(11),u64::MAX)],&alt,&mut nonce);
            assert!(matches!(failed.status,Err(TransactionError::InstructionError(4,_))),"failure occurs after complete swap preparation");
            assert!(failed.log_messages.as_ref().unwrap().iter().any(|l|l.contains("JUP6")&&l.ends_with("success")));
            let mut expected=before;let mut payer=expected[&key(242)].clone().unwrap();payer.set_lamports(payer.lamports()-failed.fee_details.total_fee());expected.insert(key(242),Some(payer));
            assert_eq!(capture(),expected,"late failure rolls back authentic swap, unwrap, rent and PIV state");
        }
        let before=capture();let result=hybrid_commit(&bank,if ratio==1{"hybrid-authentic-premium"}else{"hybrid-authentic-floor-refusal"},vec![swap_ix.clone()],&alt,&mut nonce);
        let after=capture();
        if ratio==2{
            assert_eq!(result.status,Err(TransactionError::InstructionError(3,InstructionError::Custom(6001))),"authentic Jupiter SlippageToleranceExceeded");
            assert!(result.log_messages.as_ref().unwrap().iter().any(|l|l.starts_with(&format!("Program {MANIFEST} invoke"))));
            let mut expected=before;let mut payer=expected[&key(242)].clone().unwrap();payer.set_lamports(payer.lamports()-result.fee_details.total_fee());expected.insert(key(242),Some(payer));
            assert_eq!(after,expected,"genuine router refusal rolls back every account");
            assert!(result.log_messages.as_ref().unwrap().iter().any(|l|l.contains("JUP6")));
            continue;
        }
        assert_eq!(result.status,Ok(()),"authentic composed CPI must succeed");assert!(result.executed_units<1_300_000,"practical CU headroom");
        let r=bank.get_account(&target(1)).unwrap();let bytes=r.data();let summary_tag=bytes[22];assert_eq!(summary_tag,0);
        // 88-byte absent completed summary shortens the fixed Borsh payload.
        let receipt_offset=8+883-88;assert_eq!(bytes[receipt_offset],1);
        let spent=u64at(bytes,receipt_offset+1);let debit=u64at(bytes,receipt_offset+9);let actual=u64at(bytes,receipt_offset+17);let minimum=u64at(bytes,receipt_offset+25);
        assert!(u128::from(actual)*10000>=u128::from(debit)*9500);assert_eq!(minimum,((u128::from(debit)*9500+9999)/10000)as u64);
        assert_eq!(units(&bank.get_account(&target(14)).unwrap()),19*SOL-spent);
        assert!(bank.get_account(&input).is_none()&&bank.get_account(&output).is_none()&&bank.get_account(&swap_authority).is_none());
        assert_eq!(after[&target(11)],before[&target(11)],"all operational rent recovered");
        assert_eq!(config(&before.iter().filter_map(|(k,v)|v.clone().map(|v|(*k,v))).collect()).n[1],20*SOL);
        assert_eq!(bank.get_account(&target(0)).unwrap().data()[8],1,"Config layout unchanged");
        let mut event=Sha256::digest(b"event:DistributionSwapPrepared")[..8].to_vec();event.extend(target(0).as_ref());
        for value in [0,spent,debit,actual,minimum,g.rent.minimum_balance(0),2*g.rent.minimum_balance(165)]{append(&mut event,value);}
        assert_eq!(hybrid_piv_events(result.log_messages.as_ref().unwrap()),vec![format!("Program data: {}",insuff_base64(&event))],"exact PIV-owned swap event");
        assert_eq!(hybrid_commit(&bank,"hybrid-local-swap-replay",vec![swap_ix.clone()],&alt,&mut nonce).status,
            Err(TransactionError::InstructionError(3,InstructionError::Custom(6034))));
        let start=Config::read(before[&target(0)].as_ref().unwrap());let(t,s,_)=pool_ratio(&bank.get_account(&JITO_POOL).unwrap());
        let gross=start.n[3]+value(start.n[2],t,s)+start.n[6]-start.n[1];
        let h_gross=value(gross,5900,10000);let team_gross=value(gross,1950,10000);let k_gross=value(gross,200,10000);
        let compound=value(gross,1950,10000);let split_dust=gross-h_gross-team_gross-k_gross-compound;
        let outgoing=h_gross+team_gross+k_gross;let liquid=50_000_000+g.rent.minimum_balance(0);let net=outgoing.min(liquid+actual);
        let h_net=h_gross.min(value(net,5900,8050));let team_net=team_gross.min(value(net,1950,8050));let k_net=k_gross.min(value(net,200,8050));
        let active=u64::from(bytes[666]);let kif_liability=if active==0{0}else{k_net/active*active};
        let zero_active_compound=if active==0{k_net/2}else{0};
        let expected_settled_hwm=start.n[1]+compound+split_dust+(outgoing-liquid-debit)+(net-h_net-team_net-k_net)+(liquid+actual-net)+zero_active_compound;
        let beneficiaries_before=w.recipients.map(|k|bank.get_account(&k).unwrap().lamports());let kif_before=bank.get_account(&target(13)).unwrap().lamports();
        let settlement=hybrid_commit(&bank,"hybrid-local-net-settlement",vec![settle(&w)],&alt,&mut nonce);assert_eq!(settlement.status,Ok(()));
        assert_eq!(bank.get_account(&w.recipients[0]).unwrap().lamports()-beneficiaries_before[0],h_net);
        assert_eq!(bank.get_account(&w.recipients[1]).unwrap().lamports()-beneficiaries_before[1],team_net);
        assert_eq!(bank.get_account(&target(13)).unwrap().lamports()-kif_before,k_net-zero_active_compound);
        let settled=bank.get_account(&target(0)).unwrap();let settled_config=Config::read(&settled);let settled_hwm=settled_config.n[1];
        assert_eq!(settled_hwm,expected_settled_hwm,"independent NET/compound/dust/HWM oracle");
        assert_eq!(settled_config.n[7],kif_liability);assert_eq!(settled_config.n[8],k_net-kif_liability-zero_active_compound);
        let integration=hybrid_commit(&bank,"hybrid-local-full-pending-integration",vec![integrate()],&alt,&mut nonce);assert_eq!(integration.status,Ok(()));
        let final_c=Config::read(&bank.get_account(&target(0)).unwrap());
        assert_eq!(final_c.n[1],settled_hwm+50_000_000+g.rent.minimum_balance(0));
        assert_eq!(final_c.n[2],19*SOL-spent);assert_eq!(final_c.n[5],0);assert_eq!(bank.get_account(&target(1)).unwrap().data()[8],2);
        assert_eq!(bank.get_account(&target(1)).unwrap().data()[11],0,"Idle after integration");
        emit(json!({"kind":"hybrid_authentic_local_complete","swap_cu":result.executed_units,"settlement_cu":settlement.executed_units,
            "integration_cu":integration.executed_units,"spent_units":spent,"book_debit":debit,"actual_native_output":actual,"minimum_native_output":minimum,
            "final_hwm":final_c.n[1],"net_htfp":h_net,"net_team":team_net,"net_kif_liability":kif_liability,"settled_hwm":settled_hwm,
            "full_contribution_recognized":50_000_000+g.rent.minimum_balance(0),"authentic_router_and_amm_elf":true,
            "synthetic_piv_jito_genesis_and_clock":true,"cloned_market_source_slot":fixture["sourceSlot"],"public_testnet_swap":false}));
    }
}
const LIMIT:u32=1_400_000;
const HEAP:u32=262_144;
// Pinned agave-feature-set 4.2.0 get_sysvar_syscall_enabled (SIMD-0127).
// Bind the public ID without adding a dependency just for its declaration.
const GET_SYSVAR_FEATURE:Pubkey=Pubkey::from_str_const("CLCoTADvV64PSrnR6QXty6Fwrt9Xc6EdxSJE4wLRePjq");
// Stake 5.1 uses the 9% rate from epoch zero and fixed-point stake_v2 math.
const REDUCED_COOLDOWN_FEATURE:Pubkey=Pubkey::from_str_const("GwtDQBghCTBgmX2cpEGNPxTEBUTQRaDMGTr5qychdGMj");
const STAKE_V5_1_FEATURE:Pubkey=Pubkey::from_str_const("s51VGwCAgebo2745DSUris72RavoLkXGUmVJosESCXr");
#[cfg(not(feature = "strict-reserve-sbpfv3"))]
const REQUIRED_FEATURES:[Pubkey;3]=[GET_SYSVAR_FEATURE,REDUCED_COOLDOWN_FEATURE,STAKE_V5_1_FEATURE];
#[cfg(feature = "strict-reserve-sbpfv3")]
const REQUIRED_FEATURES: [Pubkey; 5] = [
    GET_SYSVAR_FEATURE, REDUCED_COOLDOWN_FEATURE, STAKE_V5_1_FEATURE,
    Pubkey::from_str_const("5cC3foj77CWun58pC51ebHFUWavHWKarWyR5UUik7dnC"),
    Pubkey::from_str_const("B8JJXCy5amZyWG9r7EnUYLwzXSXTxG7GZ1qZ1qggo83g"),
];
// Pinned integer cooldown recurrence for the asserted fixture below: epoch 13
// retains [75_545_467,54_523_224]; epoch 14 reaches [0,0]. This is only a bound;
// real full Stake withdrawal remains the sole runtime readiness decision.
const FINALIZATION_EPOCH_BOUND:u64=14;
fn hex(b:&[u8])->String{b.iter().map(|v|format!("{v:02x}")).collect()}
fn emit(v:Value){println!("PIV1_LIFECYCLE_EVIDENCE {v}");}
fn assert_runtime_capabilities(bank:&Bank,phase:&str,capability_accounts:&Accounts){
    assert_eq!(bank.feature_set.active().len(),REQUIRED_FEATURES.len(),"exact synthetic capability profile: {phase}");
    for feature in REQUIRED_FEATURES{assert_eq!(bank.feature_set.activated_slot(&feature),Some(0));}
    assert!(bank.feature_set.snapshot().get_sysvar_syscall_enabled);
    assert!(bank.feature_set.is_active(&REDUCED_COOLDOWN_FEATURE));
    assert!(bank.feature_set.snapshot().upgrade_bpf_stake_program_to_v5_1);
    assert_eq!(bank.new_warmup_cooldown_rate_epoch(),Some(0));
    // Complete canonical feature accounts and unchanged loaded Stake executable,
    // ProgramData bytes and authority must survive genesis and every transition.
    for(key,expected)in capability_accounts{assert_eq!(bank.get_account(key).as_ref(),Some(expected),"capability account {key}: {phase}");}
    emit(json!({"kind":"feature_profile","phase":phase,"slot":bank.slot(),"epoch":bank.epoch(),
        "synthetic":true,"active_features":REQUIRED_FEATURES.map(|id|json!({"id":id.to_string(),"activated_at":0})),
        "get_sysvar_syscall_enabled":true,"reduce_stake_warmup_cooldown":true,
        "upgrade_bpf_stake_program_to_v5_1":true,"new_warmup_cooldown_rate_epoch":0,
        "feature_accounts_match_canonical_genesis":true,"stake_program_accounts_match_loaded_genesis":true}));
}
fn snapshot(bank:&Bank,phase:&str)->Accounts{
    let mut scanned=Accounts::new();bank.scan_all_accounts(|v|{if let Some((key,a,_))=v{assert!(scanned.insert(*key,a).is_none());}}).unwrap();
    let mut result=Accounts::new();for(key,a)in scanned{let read=bank.get_account(&key);if a.lamports()==0{assert!(read.is_none());continue;}
        assert_eq!(read.as_ref(),Some(&a));emit(json!({"kind":"account","phase":phase,"slot":bank.slot(),"pubkey":key.to_string(),"key_hex":hex(key.as_ref()),
            "owner":a.owner().to_string(),"owner_hex":hex(a.owner().as_ref()),"lamports":a.lamports(),"rent_epoch":a.rent_epoch(),"executable":a.executable(),"data_hex":hex(a.data())}));result.insert(key,a);}
    emit(json!({"kind":"snapshot","phase":phase,"slot":bank.slot(),"epoch":bank.epoch(),"count":result.len()}));result
}
fn loader(genesis:&mut GenesisConfig,role:&str,program:Pubkey,authority:Option<Pubkey>){
    let path=env::var(format!("PIV_LIFECYCLE_{role}_PATH")).unwrap();let hash=env::var(format!("PIV_LIFECYCLE_{role}_SHA256")).unwrap();
    let bytes=env::var(format!("PIV_LIFECYCLE_{role}_BYTES")).unwrap().parse::<usize>().unwrap();let elf=fs::read(&path).unwrap();
    assert_eq!(elf.len(),bytes);assert_eq!(format!("{:x}",Sha256::digest(&elf)),hash);assert_eq!(&elf[..4],b"\x7fELF");
    let pd=program_data(program);let program_bytes=bincode::serialize(&UpgradeableLoaderState::Program{programdata_address:pd}).unwrap();
    let mut data=bincode::serialize(&UpgradeableLoaderState::ProgramData{slot:0,upgrade_authority_address:authority}).unwrap();data.resize(45,0);data.extend(&elf);
    for(k,d,executable)in[(program,program_bytes,true),(pd,data,false)]{let mut a=account(bpf_loader_upgradeable::id(),genesis.rent.minimum_balance(d.len()),d);a.set_executable(executable);genesis.accounts.insert(k,a.into());}
    emit(json!({"kind":"artifact","role":role,"program":program.to_string(),"sha256":hash,"bytes":bytes,"path":path}));
}
fn genesis(w:&World,extras:Vec<(Pubkey,AccountSharedData)>)->GenesisConfig{
    let mut g=GenesisConfig{creation_time:100,..GenesisConfig::default()};g.rent.lamports_per_byte=6960;
    // Stake 5.1 queries EpochRewards before dispatch. Use the runtime's real
    // inactive genesis sysvar; a missing cache entry aborts the syscall in Agave.
    solana_runtime::genesis_utils::add_genesis_epoch_rewards_account(&mut g);
    g.fee_rate_governor.lamports_per_signature=5000;g.fee_rate_governor.target_lamports_per_signature=5000;
    g.fee_rate_governor.target_signatures_per_slot=0;g.fee_rate_governor.min_lamports_per_signature=5000;g.fee_rate_governor.max_lamports_per_signature=5000;
    for r in &w.roles{if r.lamports==0||[sysvar::instructions::id(),system_program::id(),TOKEN,PROGRAM,program_data(PROGRAM),JITO_PROGRAM].contains(&r.key){continue;}g.accounts.insert(r.key,r.account().into());}
    for(k,a)in extras{g.accounts.insert(k,a.into());}
    g.accounts.insert(key(242),account(system_program::id(),1000*SOL,vec![]).into());
    for(role,k,a)in[("PIV",PROGRAM,Some(w.vault)),("CALLER",SQUADS,None),("TOKEN",TOKEN,None),("POOL",JITO_PROGRAM,None),("STAKE",STAKE,None)]{loader(&mut g,role,k,a);}
    // Align the Bank with the unchanged Stake 5.1 ELF: history syscall, 9% rate,
    // and fixed-point history arithmetic. Canonical Some(0) accounts are already
    // active, not pending: Bank's epoch-boundary upgrade-buffer path only runs
    // for newly activated pending features, so no program migration is requested.
    for feature in REQUIRED_FEATURES{
        assert!(!g.accounts.contains_key(&feature));
        solana_runtime::genesis_utils::activate_feature(&mut g,feature);
    }
    g
}
fn bounded()->BankTestConfig{let mut c=BankTestConfig::default();let d=&mut c.accounts_db_config;d.num_foreground_threads=NonZeroUsize::new(1);d.num_background_threads=NonZeroUsize::new(1);
    d.read_cache_limit_bytes=Some((2*1024*1024,4*1024*1024));d.read_cache_num_shards=Some(16);d.read_cache_evict_sample_size=Some(4);d.write_cache_limit_bytes=Some(8*1024*1024);
    let i=d.index.as_mut().unwrap();i.bins=Some(2);i.num_flush_threads=NonZeroUsize::new(1);i.num_initial_accounts=Some(128);c}
fn tx(bank:&Bank,ixs:Vec<Instruction>,nonce:u32)->Transaction{
    // A changing CU limit yields distinct unsigned messages without signatures.
    let mut all=vec![ComputeBudgetInstruction::set_compute_unit_limit(LIMIT-nonce),ComputeBudgetInstruction::request_heap_frame(HEAP)];all.extend(ixs);
    Transaction::new_unsigned(Message::new_with_blockhash(&all,Some(&key(242)),&bank.last_blockhash()))
}
// Read-only diagnosis of a Bank cache assertion. No cache flush, insertion,
// account write or environment replacement occurs. The failing panic is resumed.
fn cache_diagnostic(bank:&Bank,phase:&str,t:&Transaction){
    let processor=bank.get_transaction_processor();
    let cache_poisoned=processor.global_program_cache.is_poisoned();
    let cache=processor.global_program_cache.read().unwrap_or_else(|error|error.into_inner());
    let graph=cache.fork_graph.as_ref().unwrap().upgrade().unwrap();
    let graph=graph.read().unwrap_or_else(|error|error.into_inner());
    let root=graph.root();let highest=graph.highest_slot();let current=bank.slot();
    let registered=graph.get(current);let descendants=graph.descendants();
    // Literal read-only equivalent of pinned BankForks::relationship. Its trait
    // lives in an indirect dependency; emit its inputs and label this derivation.
    let relationship=|slot:u64|{
        if !(root..=highest).contains(&slot)||!(root..=highest).contains(&current){"Unknown"}
        else if slot==current{"Equal"}
        else if registered.as_ref().is_some_and(|b|b.proper_ancestors_set().contains(&slot)){"Ancestor"}
        else if descendants.get(&current).is_some_and(|slots|slots.contains(&slot)){"Descendant"}
        else{"Unrelated"}
    };
    let mut entries=Vec::new();
    for key in &t.message.account_keys{
        let account=bank.get_account(key);
        let metadata=account.as_ref().map(|a|json!({"owner":a.owner().to_string(),"executable":a.executable(),
            "data_bytes":a.data().len(),"prefix_hex":hex(&a.data()[..a.data().len().min(12)])}));
        let versions=cache.get_slot_versions_for_tests(key).iter().map(|entry|json!({
            "type":format!("{:?}",entry.program),"account_owner":format!("{:?}",entry.account_owner),
            "deployment_slot":entry.deployment_slot,"effective_slot":entry.effective_slot,
            "environment_matches_current":entry.program.get_environment().map(|env|env==&processor.program_runtime_environment),
            "derived_fork_relationship":relationship(entry.deployment_slot),
            "root_or_fork_visible":entry.deployment_slot<=cache.latest_root_slot||matches!(relationship(entry.deployment_slot),"Equal"|"Ancestor")
        })).collect::<Vec<_>>();
        entries.push(json!({"key":key.to_string(),"account":metadata,"versions":versions}));
    }
    emit(json!({"kind":"cache_diagnostic","phase":phase,"slot":current,"epoch":bank.epoch(),
        "cache_poisoned":cache_poisoned,"cache_root_slot":cache.latest_root_slot,"fork_root":root,"fork_highest":highest,
        "current_bank_registered":registered.is_some(),"current_bank_actual_ancestors":bank.proper_ancestors_set(),
        "relationship_source":"literal pinned BankForks::relationship from read-only inputs","entries":entries}));
}
// Regression for the exact ProgramData tombstone failure reproduced in K.
// These are observations only; canonical BankForks insertion is performed by
// the epoch loop. The original slot-one entry must remain visible and unchanged.
fn assert_registered_cache(bank:&Bank,phase:&str){
    let processor=bank.get_transaction_processor();
    let cache=processor.global_program_cache.read().unwrap();
    let graph=cache.fork_graph.as_ref().unwrap().upgrade().unwrap();let graph=graph.read().unwrap();
    let current=graph.get(bank.slot()).expect("current Bank is registered in cache fork graph");
    assert!(std::ptr::eq(current.as_ref(),bank));
    assert_eq!(graph.root(),0);assert_eq!(cache.latest_root_slot,0);
    assert!(graph.highest_slot()>=bank.slot());
    let ancestors=bank.proper_ancestors_set();
    assert_eq!(graph.ancestors().get(&bank.slot()),Some(&ancestors));
    for slot in &ancestors{assert!(graph.get(*slot).is_some(),"ancestor {slot} is registered");}
    let versions=cache.get_slot_versions_for_tests(&program_data(PROGRAM));
    assert_eq!(versions.len(),1,"original metadata tombstone is retained without replacement");
    let entry=&versions[0];assert_eq!(format!("{:?}",entry.program),"ProgramCacheEntryType::Closed");
    assert_eq!(entry.deployment_slot,1);assert_eq!(entry.effective_slot,1);
    assert!(entry.program.get_environment().is_none());
    assert!(ancestors.contains(&entry.deployment_slot),"original tombstone is on the registered ancestor branch");
    emit(json!({"kind":"cache_registration","phase":phase,"slot":bank.slot(),"epoch":bank.epoch(),
        "current_bank_registered":true,"all_ancestors_registered":true,"programdata_key":program_data(PROGRAM).to_string(),
        "versions":1,"type":format!("{:?}",entry.program),"deployment_slot":entry.deployment_slot,
        "effective_slot":entry.effective_slot,"ancestor_visible":true}));
}
fn assert_zero_floor_event(logs:&[String],case:&str,committed:bool){
    // Independent literal Anchor event encoding. Exactly 57 bytes need no base64
    // padding; compare the actual production log, not a model-produced value.
    let mut payload=Sha256::digest(b"event:DistributionSettlementRecovery")[..8].to_vec();
    payload.extend(target(0).as_ref());payload.extend(0_u64.to_le_bytes());payload.extend(0_u64.to_le_bytes());payload.push(2);
    assert_eq!(payload.len(),57);let alphabet=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";let mut encoded=String::new();
    for bytes in payload.chunks_exact(3){let word=(u32::from(bytes[0])<<16)|(u32::from(bytes[1])<<8)|u32::from(bytes[2]);
        for shift in [18,12,6,0]{encoded.push(alphabet[((word>>shift)&63) as usize] as char);}}
    let expected=format!("Program data: {encoded}");assert_eq!(logs.iter().filter(|line|**line==expected).count(),1,"exact real recovery event");
    emit(json!({"kind":"settlement_recovery_event","case":case,"transaction_succeeded":committed,
        "event_data_hex":hex(&payload),"observed_protected_value":0,"recovery_flags":2}));
}
fn execute(bank:&Bank,name:&str,t:&Transaction)->TransactionCommitResult{
    assert!(t.signatures.iter().all(|s|s.as_ref().iter().all(|v|*v==0)));
    let fees=u64::from(t.message.header.num_required_signatures)*5000;
    emit(json!({"kind":"transaction","case":name,"slot":bank.slot(),"epoch":bank.epoch(),"message_hex":hex(&t.message.serialize()),"message_hash":t.message.hash().to_string(),
        "unsigned":true,"signatures":t.signatures.len(),"expected_fee":fees,"heap_bytes":HEAP,"packet_bytes":1+t.signatures.len()*64+t.message.serialize().len()}));
    let diagnose=name=="mature-finalization-pause";
    if diagnose{assert_registered_cache(bank,"before-mature-pause");cache_diagnostic(bank,"before-mature-pause",t);}
    let batch=bank.prepare_entry_batch(vec![t.clone().into()]).unwrap();
    let run=||bank.load_execute_and_commit_transactions(&batch,ExecutionRecordingConfig::new_single_setting(true),&mut Default::default(),Some(512*1024));
    let(mut results,_)=if diagnose{
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)){
            Ok(result)=>{assert_registered_cache(bank,"after-mature-pause");cache_diagnostic(bank,"after-mature-pause",t);result},
            Err(payload)=>{
                let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||cache_diagnostic(bank,"panic-mature-pause",t)));
                std::panic::resume_unwind(payload);
            }
        }
    }else{run()};
    assert_eq!(results.len(),1);let result=results.remove(0);drop(batch);
    match &result{Ok(c)=>{assert_eq!(c.fee_details.total_fee(),fees);
        if name.starts_with("initial-rounding-")&&c.executed_units==0{
            emit(json!({"kind":"initial_rounding_zero_cu_diagnostic","case":name,"status":format!("{:?}",c.status),"fee":fees,"compute_units":c.executed_units,"logs":c.log_messages}));
        }
        assert!(c.executed_units>0&&c.executed_units<=u64::from(LIMIT));
        emit(json!({"kind":"commit","case":name,"status":format!("{:?}",c.status),"fee":fees,"compute_units":c.executed_units,"logs":c.log_messages}));
        if matches!(name,"severe-settlement"|"severe-settlement-late-failure"){
            assert!(c.inner_instructions.as_ref().unwrap().iter().all(|inner|inner.is_empty()),"no CPI in payment-free recovery");
            assert_zero_floor_event(c.log_messages.as_ref().unwrap(),name,c.status.is_ok());
        }
        for(outer,inners)in c.inner_instructions.as_ref().unwrap().iter().enumerate(){for(ordinal,inner)in inners.iter().enumerate(){let ix=&inner.instruction;
            emit(json!({"kind":"cpi","case":name,"outer":outer,"ordinal":ordinal,"height":inner.stack_height,
                "program":t.message.account_keys[ix.program_id_index as usize].to_string(),"accounts":ix.accounts.iter().map(|i|t.message.account_keys[*i as usize].to_string()).collect::<Vec<_>>(),"data_hex":hex(&ix.data)}));}}
    },Err(e)=>emit(json!({"kind":"commit","case":name,"rejected":format!("{e:?}")}))}result
}
fn debit(a:&mut Accounts,k:Pubkey,n:u64){let v=a.get_mut(&k).unwrap();v.set_lamports(v.lamports().checked_sub(n).unwrap());}
fn credit(a:&mut Accounts,k:Pubkey,n:u64){let v=a.get_mut(&k).unwrap();v.set_lamports(v.lamports().checked_add(n).unwrap());}
fn bytes(a:&mut Accounts,k:Pubkey,b:Vec<u8>){a.get_mut(&k).unwrap().set_data_from_slice(&b);}
fn token_delta(a:&mut Accounts,k:Pubkey,n:i64){let v=units(&a[&k]);let mut b=a[&k].data().to_vec();put64(&mut b,64,u64::try_from(i128::from(v)+i128::from(n)).unwrap());bytes(a,k,b);}
fn config(a:&Accounts)->Config{Config::read(&a[&target(0)])}
fn round(a:&Accounts)->Round{Round::read(&a[&target(1)])}
fn write_config(a:&mut Accounts,c:Config){bytes(a,target(0),c.bytes());}
fn success(bank:&Bank,name:&str,ixs:Vec<Instruction>,nonce:&mut u32)->(Accounts,Accounts){
    let before=snapshot(bank,&format!("{name}-before"));let t=tx(bank,ixs,*nonce);*nonce+=1;let c=execute(bank,name,&t).expect("executed transaction");assert_eq!(c.status,Ok(()),"{name}");
    let after=snapshot(bank,&format!("{name}-after"));assert_eq!(before[&key(242)].lamports()-after[&key(242)].lamports(),c.fee_details.total_fee());(before,after)
}
fn rollback(bank:&Bank,name:&str,ixs:Vec<Instruction>,nonce:&mut u32,successful_program:Option<Pubkey>){
    let before=snapshot(bank,&format!("{name}-before"));let t=tx(bank,ixs,*nonce);*nonce+=1;let c=execute(bank,name,&t).expect("executed rejected transaction");assert!(c.status.is_err(),"expected {name} to reject");
    if let Some(p)=successful_program{assert_eq!(c.status,Err(TransactionError::InstructionError(3,InstructionError::InvalidInstructionData)));
        assert!(c.log_messages.as_ref().unwrap().contains(&format!("Program {p} success")),"real inner program completed before outer failure");}
    else if name=="active-finalization"{inactive_failure(&c,&t);}
    else{assert_eq!(c.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(6034))));}
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected,"all non-fee account rollback");
    assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));
    assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);
}
// Deliberately synthetic external shock, never a production instruction or
// evidence of live slashing. The balanced pair preserves capitalization and all
// account bytes; only the existing Stake/donor lamport balances change.
fn external_cooldown_loss(bank:&Bank){
    let before=snapshot(bank,"external-cooldown-loss-before");let capitalization=bank.capitalization();
    let mut expected=before.clone();assert_eq!(before[&stake(0)].owner(),&STAKE);
    assert_eq!(before[&key(220)].owner(),&system_program::id());
    assert_eq!(before[&stake(0)].lamports(),5*SOL+STAKE_RENT);
    debit(&mut expected,stake(0),1);credit(&mut expected,key(220),1);
    assert!(expected[&stake(0)].lamports()>=STAKE_RENT);
    let stake_key=stake(0);let donor_key=key(220);
    bank.store_accounts((bank.slot(),&[(&stake_key,&expected[&stake_key]),(&donor_key,&expected[&donor_key])][..]),None);
    let after=snapshot(bank,"external-cooldown-loss-after");assert_eq!(after,expected);
    let total=|accounts:&Accounts|accounts.values().map(|a|u128::from(a.lamports())).sum::<u128>();
    assert_eq!(total(&before),total(&after));assert_eq!(bank.capitalization(),capitalization);
    emit(json!({"kind":"external_cooldown_loss","synthetic":true,"production_instruction":false,"live_slashing_proof":false,
        "stake":stake_key.to_string(),"recipient":donor_key.to_string(),"lamports":1,"slot":bank.slot(),"epoch":bank.epoch(),
        "capitalization_before":capitalization,"capitalization_after":bank.capitalization(),"all_data_unchanged":true,"all_piv_accounts_unchanged":true}));
}
// Synthetic catastrophic external-pool deficit, distinct from loss on PIV's
// withdrawn temporary Stake. Never mutate PIV state, pool accounting or any data
// bytes. The real SPL maintenance instructions alone publish the changed ratio.
fn external_pool_loss(bank:&Bank,nonce:&mut u32){
    assert_eq!(bank.epoch(),14);let before=snapshot(bank,"external-pool-loss-before");let capitalization=bank.capitalization();
    assert_eq!(pool_ratio(&before[&JITO_POOL]),(1_191_391_363_639,1_092_108_750_001,14));
    assert_eq!(units(&before[&target(14)]),111_108_750_001);
    let mut expected=before.clone();let mut lost=0_u64;
    for(key,balance)in[(key(202),1_187_997_717_120),(source(0),1_002_282_880),(source(1),2_393_646_519)]{
        assert_eq!(before[&key].owner(),&STAKE);assert_eq!(before[&key].lamports(),balance);
        assert_eq!(u64at(before[&key].data(),4),STAKE_RENT);
        let delta=balance-STAKE_RENT;debit(&mut expected,key,delta);lost=lost.checked_add(delta).unwrap();
    }
    assert_eq!(lost,1_191_386_797_879);assert_eq!(before[&key(220)].owner(),&system_program::id());credit(&mut expected,key(220),lost);
    let reserve=key(202);let first=source(0);let second=source(1);let recipient=key(220);
    bank.store_accounts((bank.slot(),&[(&reserve,&expected[&reserve]),(&first,&expected[&first]),
        (&second,&expected[&second]),(&recipient,&expected[&recipient])][..]),None);
    let after=snapshot(bank,"external-pool-loss-after");assert_eq!(after,expected);
    let total=|a:&Accounts|a.values().map(|v|u128::from(v.lamports())).sum::<u128>();
    assert_eq!(total(&before),total(&after));assert_eq!(bank.capitalization(),capitalization);
    emit(json!({"kind":"external_pool_loss","synthetic":true,"production_instruction":false,"live_slashing_proof":false,
        "lamports":lost,"epoch":bank.epoch(),"recipient":recipient.to_string(),"affected_stake_accounts":[reserve.to_string(),first.to_string(),second.to_string()],
        "capitalization_before":capitalization,"capitalization_after":bank.capitalization(),"all_data_unchanged":true,"all_piv_accounts_unchanged":true,
        "withdrawn_legs_unchanged":true,"retained_rent_per_source":STAKE_RENT}));
    let(before,after)=success(bank,"severe-pool-maintenance",vec![update_validators(),update_pool()],nonce);let mut expected=before.clone();
    let mut list=before[&key(201)].data().to_vec();for i in 0..2{put64(&mut list,9+i*73,STAKE_RENT);}bytes(&mut expected,key(201),list);
    let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,2*STAKE_RENT);bytes(&mut expected,JITO_POOL,pool);
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    assert_eq!(pool_ratio(&after[&JITO_POOL]),(4_565_760,1_092_108_750_001,14));
    assert_eq!(value(units(&after[&target(14)]),4_565_760,1_092_108_750_001),464_510);
    // Reserve-only depletion is insufficient: the remaining validator balances
    // would still value these units above the 100,000,000 committed pending use.
    assert_eq!(value(111_108_750_001,3_395_929_399,1_092_108_750_001),345_494_412);
}
fn assert_early_pool_finalization(before:&Accounts,after:&Accounts){
    let native=before[&stake(1)].lamports()-STAKE_RENT;assert_eq!(native,3_608_636_361);
    let metadata=before[&leg(1)].lamports();assert_eq!(metadata,2_721_360);let prior=round(before);assert_eq!(prior.cumulative[13],0);
    let mut expected=before.clone();expected.remove(&stake(1));expected.remove(&leg(1));credit(&mut expected,target(12),native);credit(&mut expected,target(11),STAKE_RENT+metadata);
    let mut header=before[&target(1)].data().to_vec();header[11]=4;header[12]=2;
    for(j,delta)in[(5,native),(6,native+STAKE_RENT),(7,STAKE_RENT),(8,metadata),(13,1),(14,native)]{round_cumulative(&mut header,j,prior.cumulative[j]+delta);}
    bytes(&mut expected,target(1),header);expect_fee(&mut expected,before,after);assert_eq!(*after,expected);
    assert_eq!(after[&stake(0)],before[&stake(0)]);assert_eq!(after[&leg(0)],before[&leg(0)]);
}
fn recovery_rejection(bank:&Bank,name:&str,ix:Instruction,nonce:&mut u32){
    let before=snapshot(bank,&format!("{name}-before"));let t=tx(bank,vec![ix],*nonce);*nonce+=1;
    let c=execute(bank,name,&t).unwrap();
    assert_eq!(c.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(6073))));
    assert!(c.inner_instructions.as_ref().unwrap().iter().all(|inner|inner.is_empty()));
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);
    assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));
    assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);
}
fn assert_loss_finalization(before:&Accounts,after:&Accounts){
    let native=before[&stake(0)].lamports()-STAKE_RENT;assert_eq!(native,5*SOL-1);
    let metadata=before[&leg(0)].lamports();let prior=round(before);assert_eq!(prior.cumulative[13],1);
    let mut expected=before.clone();expected.remove(&stake(0));expected.remove(&leg(0));
    credit(&mut expected,target(12),native);credit(&mut expected,target(11),STAKE_RENT+metadata);
    let mut header=before[&target(1)].data().to_vec();header[11]=4;header[12]=1;
    for(j,delta)in[(5,native+1),(6,native+STAKE_RENT),(7,STAKE_RENT),(8,metadata),(10,1),(13,1),(14,native)]{
        round_cumulative(&mut header,j,prior.cumulative[j]+delta);
    }
    bytes(&mut expected,target(1),header);expect_fee(&mut expected,before,after);assert_eq!(*after,expected);
    assert_eq!(after[&target(0)],before[&target(0)],"HWM, pending and KIF remain byte-identical");
}
fn failed_outer()->Instruction{Instruction{program_id:PROGRAM,accounts:vec![],data:vec![0]}}
fn expect_fee(expected:&mut Accounts,before:&Accounts,after:&Accounts){let fee=before[&key(242)].lamports()-after[&key(242)].lamports();debit(expected,key(242),fee);}

fn inactive_failure(c:&solana_svm::transaction_commit_result::CommittedTransaction,t:&Transaction){
    assert_eq!(c.status,Err(TransactionError::InstructionError(2,InstructionError::InsufficientFunds)));
    assert!(c.log_messages.as_ref().unwrap().iter().any(|line|line.starts_with(&format!("Program {STAKE} failed:"))));
    assert!(c.inner_instructions.as_ref().unwrap()[2].iter().any(|inner|t.message.account_keys[inner.instruction.program_id_index as usize]==STAKE
        &&inner.instruction.data.starts_with(&4_u32.to_le_bytes())),"actual Stake full-withdrawal attempted");
}
fn assert_finalization(before:&Accounts,after:&Accounts,i:u64){
    let native=before[&stake(i)].lamports()-STAKE_RENT;let metadata=before[&leg(i)].lamports();let prior=round(before);
    let delegated=u64at(before[&stake(i)].data(),156);assert!(native>=delegated);
    let mut expected=before.clone();expected.remove(&stake(i));expected.remove(&leg(i));credit(&mut expected,target(12),native);credit(&mut expected,target(11),STAKE_RENT+metadata);
    let mut header=before[&target(1)].data().to_vec();for(j,delta)in[(5,delegated),(6,native+STAKE_RENT),(7,STAKE_RENT),(8,metadata),(13,1),(14,native)]{round_cumulative(&mut header,j,prior.cumulative[j]+delta);}
    if prior.cumulative[13]+1==2{header[11]=2;}bytes(&mut expected,target(1),header);expect_fee(&mut expected,before,after);assert_eq!(*after,expected);
}

// Pause rejection must be the actual PIV guard, before every nested CPI. A
// complete Bank map proves fee-only effects; duplicate processing charges no fee.
fn paused_rejection(bank:&Bank,name:&str,ix:Instruction,nonce:&mut u32){
    let before=snapshot(bank,&format!("{name}-before"));let t=tx(bank,vec![ix],*nonce);*nonce+=1;
    let c=execute(bank,name,&t).unwrap();
    assert_eq!(c.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(6035))));
    assert!(c.inner_instructions.as_ref().unwrap().iter().all(|inner|inner.is_empty()));
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);
    assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));
    assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);
}
fn set_pause(bank:&Bank,name:&str,ix:&Instruction,paused:bool,nonce:&mut u32){
    let(before,after)=success(bank,name,vec![ix.clone()],nonce);let mut expected=before.clone();
    let mut config=before[&target(0)].data().to_vec();assert_eq!(config[10],u8::from(!paused));config[10]=u8::from(paused);bytes(&mut expected,target(0),config);
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
}
fn pause_gate(bank:&Bank,name:&str,governance:&[Instruction],pair:usize,blocked:Instruction,nonce:&mut u32){
    set_pause(bank,&format!("{name}-pause"),&governance[pair*2],true,nonce);
    paused_rejection(bank,&format!("{name}-paused"),blocked,nonce);
    set_pause(bank,&format!("{name}-unpause"),&governance[pair*2+1],false,nonce);
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Profile{Positive,CooldownLoss,EarlyPoolLoss,SettlementPoolLoss}
#[test]
fn complete_delayed_production_lifecycle(){run_lifecycle(Profile::Positive);}
#[test]
fn cooldown_loss_recovery_production_lifecycle(){run_lifecycle(Profile::CooldownLoss);}
#[test]
fn early_pool_loss_recovery_production_lifecycle(){run_lifecycle(Profile::EarlyPoolLoss);}
#[test]
fn settlement_pool_loss_recovery_production_lifecycle(){run_lifecycle(Profile::SettlementPoolLoss);}

fn run_lifecycle(profile:Profile){
    let cooldown_loss=profile==Profile::CooldownLoss;
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);
    assert!(path.is_absolute());assert_eq!(path.parent().unwrap().canonicalize().unwrap(),path.parent().unwrap());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(mut w,mut extras)=external_world();let governance=pause_governance(&mut w,&mut extras);let g=genesis(&w,extras);let leader=SlotLeader{id:key(246),vote_address:key(247)};
    // Bank genesis stores these canonical account fields unchanged; retain the
    // helper's complete account (including rent_epoch) as the independent oracle.
    let mut capability_accounts=Accounts::new();
    for feature in REQUIRED_FEATURES{
        let account=AccountSharedData::from(g.accounts[&feature].clone());
        assert_eq!(account.owner(),&solana_sdk_ids::feature::id());assert!(!account.executable());
        assert_eq!(account.lamports(),g.rent.minimum_balance(account.data().len()).max(1));
        capability_accounts.insert(feature,account);
    }
    for key in [STAKE,program_data(STAKE)]{capability_accounts.insert(key,AccountSharedData::from(g.accounts[&key].clone()));}
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    assert_runtime_capabilities(&root,"root",&capability_accounts);
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let mut bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    assert_runtime_capabilities(&bank,"initial-child",&capability_accounts);
    emit(json!({"kind":"fixture","genesis_hash":g.hash().to_string(),"synthetic_external_pool":true,"synthetic_governance":true,"real_token":"8.0.0","real_pool":"2.0.3","real_stake":"5.1.0","heap_bytes":HEAP,"unsigned":true,"economic_piv_seeded":false}));
    let initial=snapshot(&bank,"initial");for i in 0..16{assert!(!initial.contains_key(&target(i)));}
    let epoch_rewards=&initial[&sysvar::epoch_rewards::id()];
    assert_eq!(epoch_rewards,&account(sysvar::id(),g.rent.minimum_balance(81),vec![0;81]));
    emit(json!({"kind":"epoch_rewards_genesis","source":"pinned runtime genesis helper","bytes":81,"active":false,"helper_activates_features":false}));
    let(before,after)=success(&bank,"initialize",vec![w.outer.clone()],&mut nonce);
    let mut expected=before.clone();let states=w.state_bytes();for i in 0..16{let data=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};expected.insert(target(i),account(World::target_owner(i),w.target_balance(i),data));}
    debit(&mut expected,w.roles[w.payer].key,w.shortfall());expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let funding=solana_system_interface::instruction::transfer(&key(220),&target(11),50_000_000);
    let(before,after)=success(&bank,"fund-operations",vec![funding],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),50_000_000);credit(&mut expected,target(11),50_000_000);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    rollback(&bank,"pause-late-failure",vec![governance[0].clone(),failed_outer()],&mut nonce,Some(PROGRAM));
    set_pause(&bank,"intake-pause",&governance[0],true,&mut nonce);
    paused_rejection(&bank,"explicit-sol-paused",deposit_sol(1),&mut nonce);
    paused_rejection(&bank,"explicit-jito-paused",deposit_token(1),&mut nonce);
    let(before,after)=success(&bank,"direct-intake-paused",vec![solana_system_interface::instruction::transfer(&key(220),&target(9),1),direct_token(1)],&mut nonce);
    let mut expected=before.clone();debit(&mut expected,key(220),1);credit(&mut expected,target(9),1);token_delta(&mut expected,key(221),-1);token_delta(&mut expected,target(15),1);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"reconcile-direct-paused",vec![reconcile_pending()],&mut nonce);let mut expected=before.clone();let mut c=config(&before);c.n[4]+=1;c.n[5]+=1;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"heartbeat-paused",vec![heartbeat(&w)],&mut nonce);let mut expected=before.clone();let mut reward=before[&target(3)].data().to_vec();reward[51]=1;put64(&mut reward,52,0);bytes(&mut expected,target(3),reward);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    paused_rejection(&bank,"bootstrap-paused",bootstrap(),&mut nonce);
    set_pause(&bank,"intake-unpause",&governance[1],false,&mut nonce);
    rollback(&bank,"intake-late-failure",vec![deposit_sol(100*SOL),failed_outer()],&mut nonce,Some(system_program::id()));
    let(before,after)=success(&bank,"intake-sol",vec![deposit_sol(100*SOL-1)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),100*SOL-1);credit(&mut expected,target(9),100*SOL-1);let mut c=config(&before);c.n[5]+=100*SOL-1;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"intake-jito",vec![deposit_token(19*SOL-1)],&mut nonce);let mut expected=before.clone();token_delta(&mut expected,key(221),-((19*SOL-1) as i64));token_delta(&mut expected,target(15),(19*SOL-1) as i64);let mut c=config(&before);c.n[4]+=19*SOL-1;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"bootstrap",vec![bootstrap()],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(9),100*SOL);credit(&mut expected,target(10),100*SOL);token_delta(&mut expected,target(15),-(19*SOL as i64));token_delta(&mut expected,target(14),19*SOL as i64);let mut c=config(&before);c.n[1]=119*SOL;c.n[2]=19*SOL;c.n[3]=100*SOL;c.n[4]=0;c.n[5]=0;c.n[9]=119*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    pause_gate(&bank,"principal-stake",&governance,1,principal_deposit(100*SOL),&mut nonce);
    rollback(&bank,"pool-deposit-late-failure",vec![principal_deposit(100*SOL),failed_outer()],&mut nonce,Some(JITO_PROGRAM));
    let(before,after)=success(&bank,"principal-stake",vec![principal_deposit(100*SOL)],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(10),100*SOL);credit(&mut expected,key(202),100*SOL);token_delta(&mut expected,target(14),100*SOL as i64);
    let mut p=before[&JITO_POOL].data().to_vec();put64(&mut p,258,1100*SOL);put64(&mut p,266,1100*SOL);bytes(&mut expected,JITO_POOL,p);let mut mint=before[&JITO_MINT].data().to_vec();put64(&mut mint,36,1100*SOL);bytes(&mut expected,JITO_MINT,mint);let mut c=config(&before);c.n[2]=119*SOL;c.n[3]=0;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    // An external reserve donation followed by the actual SPL update changes
    // official pool value. This is a local yield stimulus, not inflation proof.
    let(before,after)=success(&bank,"external-yield-stimulus",vec![solana_system_interface::instruction::transfer(&key(220),&key(202),100*SOL),update_pool()],&mut nonce);
    let mut expected=before.clone();debit(&mut expected,key(220),100*SOL);credit(&mut expected,key(202),100*SOL);
    let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,1200*SOL);bytes(&mut expected,JITO_POOL,pool);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"guardian-heartbeat",vec![heartbeat(&w)],&mut nonce);let mut expected=before.clone();let mut reward=before[&target(3)].data().to_vec();reward[51]=1;put64(&mut reward,52,0);bytes(&mut expected,target(3),reward);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"pending-before-snapshot",vec![deposit_sol(SOL/10)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),SOL/10);credit(&mut expected,target(9),SOL/10);let mut c=config(&before);c.n[5]+=SOL/10;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    pause_gate(&bank,"preparation",&governance,2,prepare(),&mut nonce);
    let(before,after)=success(&bank,"prepare-withdrawal",vec![prepare()],&mut nonce);let r=round(&after);assert_eq!(r.state,1);assert_eq!(r.seq,0);let gross=value(119*SOL,1200*SOL,1100*SOL)-119*SOL;
    assert_eq!(r.snapshot[11],gross);let htfp=value(gross,5900,10000);let team=value(gross,1950,10000);let kif=value(gross,200,10000);let compound=value(gross,1950,10000);let splitdust=gross-htfp-team-kif-compound;let outgoing=htfp+team+kif;
    assert_eq!(&r.snapshot[13..19],&[htfp,compound,team,kif,splitdust,outgoing]);assert_eq!(r.snapshot[20],SOL/10);
    let budget=outgoing-SOL/10;let target_q=(((u128::from(budget)+1)*u128::from(1100*SOL)-1)/u128::from(1200*SOL)) as u64;assert_eq!(r.snapshot[22],target_q);assert!(value(target_q,1200*SOL,1100*SOL)>5*SOL+SOL);
    let mut expected=before.clone();debit(&mut expected,target(9),SOL/10);credit(&mut expected,target(12),SOL/10);let mut c=config(&before);c.prepared=Some(bank.clock().unix_timestamp as u64);c.n[0]=1;write_config(&mut expected,c);bytes(&mut expected,target(1),prepared_bytes(&w,bank.clock().unix_timestamp as u64,bank.slot(),bank.epoch(),gross,target_q));expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"pending-after-snapshot",vec![deposit_sol(SOL/5),deposit_token(SOL/2)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),SOL/5);credit(&mut expected,target(9),SOL/5);token_delta(&mut expected,key(221),-(SOL as i64/2));token_delta(&mut expected,target(15),SOL as i64/2);let mut c=config(&before);c.n[5]+=SOL/5;c.n[4]+=SOL/2;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    pause_gate(&bank,"leg-initiation",&governance,3,initiate(0),&mut nonce);
    for i in 0..2{
        rollback(&bank,&format!("leg-{i}-late-failure"),vec![initiate(i),failed_outer()],&mut nonce,Some(JITO_PROGRAM));
        let(before,after)=success(&bank,&format!("leg-{i}"),vec![initiate(i)],&mut nonce);let prior=round(&before);let r=round(&after);let(t,s,_)=pool_ratio(&before[&JITO_POOL]);
        let maximum=((((5*SOL) as u128+1)*u128::from(s)-1)/u128::from(t)) as u64;let q=(target_q-prior.cumulative[0]).min(maximum);let native=value(q,t,s);assert!(native>=SOL);
        assert_eq!(r.cumulative[0],prior.cumulative[0]+q);assert_eq!(r.cumulative[2],prior.cumulative[2]+q);assert_eq!(r.cumulative[4],prior.cumulative[4]+native);assert_eq!(r.cumulative[12],i+1);
        assert_eq!(units(&before[&target(14)])-units(&after[&target(14)]),q);assert_eq!(pool_ratio(&after[&JITO_POOL]),(t-native,s-q,bank.epoch()));
        assert_eq!(before[&source(i as u8)].lamports()-after[&source(i as u8)].lamports(),native);assert_eq!(after[&stake(i)].lamports(),native+STAKE_RENT);
        assert_eq!(u64at(after[&stake(i)].data(),172),bank.epoch());assert_eq!(before[&target(0)],after[&target(0)]);
        let mut expected=before.clone();debit(&mut expected,source(i as u8),native);
        let mut source_data=before[&source(i as u8)].data().to_vec();put64(&mut source_data,156,6*SOL-native);bytes(&mut expected,source(i as u8),source_data);
        let mut destination=stake_state(Some(key(210+i as u8)),native);destination[12..44].copy_from_slice(authority().as_ref());destination[44..76].copy_from_slice(authority().as_ref());put64(&mut destination,172,bank.epoch());
        expected.insert(stake(i),account(STAKE,native+STAKE_RENT,destination));let metadata_rent=g.rent.minimum_balance(LEG_SIZE);
        expected.insert(leg(i),account(PROGRAM,metadata_rent,leg_bytes(i,bank.epoch(),t,s,q,native,prior.snapshot[23])));debit(&mut expected,target(11),STAKE_RENT+metadata_rent);
        token_delta(&mut expected,target(14),-(q as i64));let mut mint=before[&JITO_MINT].data().to_vec();let next_supply=u64at(&mint,36)-q;put64(&mut mint,36,next_supply);bytes(&mut expected,JITO_MINT,mint);
        let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t-native);put64(&mut pool,266,s-q);bytes(&mut expected,JITO_POOL,pool);
        let mut list=before[&key(201)].data().to_vec();put64(&mut list,9+i as usize*73,6*SOL+STAKE_RENT-native);bytes(&mut expected,key(201),list);
        let mut header=before[&target(1)].data().to_vec();for(j,delta)in[(0,q),(2,q),(3,native),(4,native),(11,1),(12,1)]{round_cumulative(&mut header,j,prior.cumulative[j]+delta);}bytes(&mut expected,target(1),header);
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    }
    let assigned=snapshot(&bank,"all-legs-assigned");assert_eq!(round(&assigned).cumulative[0],target_q);assert_eq!(round(&assigned).cumulative[12],2);
    if cooldown_loss{external_cooldown_loss(&bank);}
    rollback(&bank,"active-finalization",vec![finalize(0)],&mut nonce,None);
    // Advance real Bank epochs/history. No PIV/external economic account writes.
    let operations_before=assigned[&target(11)].lamports();let mut finalized=0;
    // Bind the finite bound to this fixture's actual assigned delegation totals.
    assert_eq!([u64at(assigned[&stake(0)].data(),156),u64at(assigned[&stake(1)].data(),156)],[5_000_000_000,3_608_636_361]);
    assert_eq!(u64at(assigned[&source(0)].data(),156)+u64at(assigned[&source(1)].data(),156),3_391_363_639);
    for i in 0..2{assert_eq!(u64at(assigned[&stake(i)].data(),164),u64::MAX);assert_eq!(u64at(assigned[&stake(i)].data(),172),0);}
    for epoch in 1..=FINALIZATION_EPOCH_BOUND{
        let slot=bank.epoch_schedule().get_first_slot_in_epoch(epoch);
        // Construct before taking the fork write lock: Bank construction itself
        // may consult the program cache and its fork graph.
        let warped=Bank::warp_from_parent(bank,leader,slot);
        let warped=forks.write().unwrap().insert(warped).clone_without_scheduler();
        assert_runtime_capabilities(&warped,"epoch-warp",&capability_accounts);
        assert_registered_cache(&warped,"epoch-warp");
        bank=Bank::new_from_parent_with_bank_forks(&forks,warped,leader,slot+1);assert_eq!(bank.epoch(),epoch);
        assert_runtime_capabilities(&bank,"epoch-child",&capability_accounts);
        assert_registered_cache(&bank,"epoch-child");
        let(before,after)=success(&bank,&format!("epoch-{epoch}-pool-update"),vec![update_validators(),update_pool()],&mut nonce);
        let mut expected=before.clone();let mut pool=before[&JITO_POOL].data().to_vec();let(t,s,_)=pool_ratio(&before[&JITO_POOL]);put64(&mut pool,274,epoch);put64(&mut pool,419,s);put64(&mut pool,427,t);bytes(&mut expected,JITO_POOL,pool);
        let mut list=before[&key(201)].data().to_vec();for i in 0..2{put64(&mut list,25+i*73,epoch);}bytes(&mut expected,key(201),list);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        if profile==Profile::EarlyPoolLoss&&epoch==14{
            external_pool_loss(&bank,&mut nonce);
            rollback(&bank,"early-recovery-late-failure",vec![finalize(1),failed_outer()],&mut nonce,Some(STAKE));
            let(before,after)=success(&bank,"early-recovery-finalization",vec![finalize(1)],&mut nonce);assert_early_pool_finalization(&before,&after);
            let r=round(&after);let c=config(&after);assert_eq!(r.state,4);assert_eq!(r.cumulative[13],1);
            assert_eq!(r.cumulative[9],0);assert_eq!(r.cumulative[10],0);assert_eq!(after[&target(1)].data()[12],2);
            assert_eq!(after[&target(0)],assigned[&target(0)]);assert_eq!(c.n[1],119*SOL);assert_eq!(c.n[5],3*SOL/10);assert_eq!(c.n[4],SOL/2);
            assert_eq!(after[&stake(0)],assigned[&stake(0)]);assert_eq!(after[&leg(0)],assigned[&leg(0)]);
            assert_eq!(after[&target(11)].lamports(),operations_before+STAKE_RENT+2_721_360);
            for key in w.recipients.into_iter().chain([target(13)]).chain((3..9).map(target)){assert_eq!(after[&key],assigned[&key]);}
            let residual=value(c.n[2]-target_q,4_565_760,1_092_108_750_001)+c.n[3];assert_eq!(residual,464_510);assert!(residual<r.snapshot[26]);assert!(residual<r.snapshot[20]);
            for(name,ix)in[("early-recovery-settlement",settle(&w)),("early-recovery-integration",integrate()),("early-recovery-companion",finalize(0))]{recovery_rejection(&bank,name,ix,&mut nonce);}
            emit(json!({"kind":"early_pool_loss_complete","status":"PASS","transactions":nonce,"legs":2,"finalized_legs":1,"epoch":bank.epoch(),
                "pool_total":4_565_760,"pool_supply":1_092_108_750_001_u64,"residual_value":residual,"pending_used":100_000_000,
                "cooldown_loss_lamports":0,"recovery_state":4,"recovery_flags":2,"protected_hwm":c.n[1],"pending_sol":c.n[5],"pending_tokens":c.n[4],
                "recovered_stake_rent":r.cumulative[7],"recovered_metadata_rent":r.cumulative[8],"temporary_accounts_closed":2,"outstanding_leg":0,
                "outstanding_stake_lamports":after[&stake(0)].lamports(),"outstanding_metadata_lamports":after[&leg(0)].lamports(),"companion_unchanged":true,
                "beneficiary_paid":0,"kif_claimed":0,"synthetic_external_loss":true,"synthetic_loss_conservation":true,"zero_floor_executed":false,
                "live_ready":false,"signature_verified":false,"actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","Stake5.1.0"]}));return;
        }
        if finalized==0{
            let before=snapshot(&bank,&format!("epoch-{epoch}-finalization-before"));let t=tx(&bank,vec![finalize(1)],nonce);nonce+=1;let c=execute(&bank,&format!("epoch-{epoch}-finalize-second"),&t).unwrap();let after=snapshot(&bank,&format!("epoch-{epoch}-finalization-after"));
            if c.status.is_err(){inactive_failure(&c,&t);let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);continue;}
            assert_finalization(&before,&after,1);assert_eq!(round(&after).cumulative[13],1);
        }
        pause_gate(&bank,"mature-finalization",&governance,4,finalize(0),&mut nonce);
        if cooldown_loss{rollback(&bank,"loss-finalization-late-failure",vec![finalize(0),failed_outer()],&mut nonce,Some(STAKE));}
        let(before,after)=success(&bank,"finalize-first",vec![finalize(0)],&mut nonce);assert_eq!(round(&after).cumulative[13],2);
        if cooldown_loss{assert_loss_finalization(&before,&after);}else{assert_eq!(round(&after).state,2);assert_finalization(&before,&after,0);}
        finalized=2;break;
    }
    assert_eq!(finalized,2,"bounded real deactivation progression must complete");
    if cooldown_loss{
        let recovered=snapshot(&bank,"cooldown-loss-recovery");let r=round(&recovered);let c=config(&recovered);
        assert_eq!(bank.epoch(),14);assert_eq!(r.state,4);assert_eq!(recovered[&target(1)].data()[12],1);
        assert_eq!(r.cumulative[9],0);assert_eq!(r.cumulative[10],1);assert_eq!(r.cumulative[13],2);
        let metadata_rents=assigned[&leg(0)].lamports()+assigned[&leg(1)].lamports();
        assert_eq!(r.cumulative[7],2*STAKE_RENT);assert_eq!(r.cumulative[8],metadata_rents);
        assert_eq!(recovered[&target(11)].lamports(),operations_before+2*STAKE_RENT+metadata_rents);
        for key in [stake(0),stake(1),leg(0),leg(1)]{assert!(!recovered.contains_key(&key));}
        assert_eq!(recovered[&target(0)],assigned[&target(0)]);assert_eq!(c.n[1],119*SOL);
        assert_eq!(c.n[5],3*SOL/10);assert_eq!(c.n[4],SOL/2);
        for key in w.recipients.into_iter().chain([target(13)]).chain((3..9).map(target)){
            assert_eq!(recovered[&key],assigned[&key],"no beneficiary or KIF payout/credit");
        }
        for(name,ix)in[("recovery-settlement",settle(&w)),("recovery-integration",integrate()),("recovery-finalization",finalize(0))]{
            recovery_rejection(&bank,name,ix,&mut nonce);
        }
        emit(json!({"kind":"cooldown_loss_complete","status":"PASS","transactions":nonce,"legs":2,"finalized_legs":2,"epoch":bank.epoch(),
            "loss_lamports":1,"recovery_state":r.state,"recovery_flags":1,"protected_hwm":c.n[1],"pending_sol":c.n[5],"pending_tokens":c.n[4],
            "recovered_stake_rent":r.cumulative[7],"recovered_metadata_rent":r.cumulative[8],"temporary_accounts_closed":4,
            "beneficiary_paid":0,"kif_claimed":0,"synthetic_external_loss":true,"synthetic_loss_conservation":true,
            "live_ready":false,"signature_verified":false,"actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","Stake5.1.0"]}));
        return;
    }
    if profile==Profile::SettlementPoolLoss{
        external_pool_loss(&bank,&mut nonce);let projected=snapshot(&bank,"before-severe-settlement");let r=round(&projected);let c=config(&projected);
        assert_eq!(r.state,2);assert_eq!(r.cumulative[13],2);assert_eq!(r.cumulative[9],0);assert_eq!(r.cumulative[10],0);
        let eligible=r.snapshot[20]+r.cumulative[5];let net=eligible.min(outgoing);
        let paid=value(net,5900,8050).min(htfp)+value(net,1950,8050).min(team)+value(net,200,8050).min(kif);
        let floor=g.rent.minimum_balance(0);let remaining_escrow=projected[&target(12)].lamports()-floor-paid;assert_eq!(remaining_escrow,2);
        let retained=projected[&target(10)].lamports()-floor+value(units(&projected[&target(14)]),4_565_760,1_092_108_750_001)+remaining_escrow;
        assert_eq!(retained,464_512);assert_eq!(r.snapshot[20],100_000_000);assert!(retained<r.snapshot[20]);
        rollback(&bank,"severe-settlement-late-failure",vec![settle(&w),failed_outer()],&mut nonce,Some(PROGRAM));
        let(before,after)=success(&bank,"severe-settlement",vec![settle(&w)],&mut nonce);let mut expected=before.clone();
        let mut header=before[&target(1)].data().to_vec();header[11]=4;header[12]=2;bytes(&mut expected,target(1),header);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        assert_eq!(after[&target(0)],assigned[&target(0)]);assert_eq!(round(&after).state,4);
        let metadata_rents=assigned[&leg(0)].lamports()+assigned[&leg(1)].lamports();assert_eq!(r.cumulative[7],2*STAKE_RENT);assert_eq!(r.cumulative[8],metadata_rents);
        assert_eq!(after[&target(11)].lamports(),operations_before+2*STAKE_RENT+metadata_rents);
        for key in [stake(0),stake(1),leg(0),leg(1)]{assert!(!after.contains_key(&key));}
        for key in w.recipients.into_iter().chain([target(13)]).chain((3..9).map(target)){assert_eq!(after[&key],assigned[&key]);}
        for(name,ix)in[("severe-recovery-settlement",settle(&w)),("severe-recovery-integration",integrate()),("severe-recovery-finalization",finalize(0))]{recovery_rejection(&bank,name,ix,&mut nonce);}
        emit(json!({"kind":"settlement_pool_loss_complete","status":"PASS","transactions":nonce,"legs":2,"finalized_legs":2,"epoch":bank.epoch(),
            "pool_total":4_565_760,"pool_supply":1_092_108_750_001_u64,"token_value":464_510,"projected_retained":retained,"pending_used":r.snapshot[20],
            "observed_protected_value":0,"recovery_event_verified":true,"zero_floor_executed":true,"cooldown_loss_lamports":0,"recovery_state":4,"recovery_flags":2,
            "protected_hwm":c.n[1],"pending_sol":c.n[5],"pending_tokens":c.n[4],"recovered_stake_rent":r.cumulative[7],"recovered_metadata_rent":r.cumulative[8],
            "temporary_accounts_closed":4,"beneficiary_paid":0,"kif_claimed":0,"synthetic_external_loss":true,"synthetic_loss_conservation":true,
            "live_ready":false,"signature_verified":false,"actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","Stake5.1.0"]}));return;
    }
    // Preserved G correctly required recovery: projected protected value was one
    // lamport below the settled HWM. This fresh success fixture adds an explicit
    // external economic stimulus, never resetting or bypassing that recovery.
    // At this exact ratio, 3 reserve lamports are the minimum needed to increase
    // the held principal token floor by 1; frozen distribution amounts stay fixed.
    let(before,after)=success(&bank,"external-reserve-appreciation",vec![solana_system_interface::instruction::transfer(&key(220),&key(202),3),update_pool()],&mut nonce);
    let mut expected=before.clone();debit(&mut expected,key(220),3);credit(&mut expected,key(202),3);
    let(t,s,_)=pool_ratio(&before[&JITO_POOL]);let q=units(&before[&target(14)]);let prior_value=value(q,t,s);
    assert_eq!((q,t,s),(111_108_750_001,1_191_391_363_639,1_092_108_750_001));
    assert_eq!(value(q,t+2,s),prior_value);assert_eq!(value(q,t+3,s),prior_value+1);
    let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t+3);bytes(&mut expected,JITO_POOL,pool);
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    assert_eq!(after[&target(1)],before[&target(1)],"frozen round remains unchanged");
    assert_eq!(value(units(&after[&target(14)]),pool_ratio(&after[&JITO_POOL]).0,s),121_209_545_456);
    let before_settle=snapshot(&bank,"before-settlement");let r=round(&before_settle);assert_eq!(r.cumulative[9],0);assert_eq!(r.cumulative[10],0);
    let metadata_rents=assigned[&leg(0)].lamports()+assigned[&leg(1)].lamports();
    assert_eq!(r.cumulative[7],2*STAKE_RENT);assert_eq!(r.cumulative[8],metadata_rents);
    assert_eq!(before_settle[&target(11)].lamports(),operations_before+2*STAKE_RENT+metadata_rents);
    let eligible=r.snapshot[20]+r.cumulative[5];let net=eligible.min(outgoing);let paid_h=value(net,5900,8050).min(htfp);let paid_t=value(net,1950,8050).min(team);let paid_k=value(net,200,8050).min(kif);let paid=paid_h+paid_t+paid_k;let dust=net-paid;let conservative=eligible-net;
    pause_gate(&bank,"settlement",&governance,5,settle(&w),&mut nonce);
    rollback(&bank,"settlement-late-failure",vec![settle(&w),failed_outer()],&mut nonce,Some(PROGRAM));
    let(before,after)=success(&bank,"settlement",vec![settle(&w)],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(12),paid);credit(&mut expected,w.recipients[0],paid_h);credit(&mut expected,w.recipients[1],paid_t);credit(&mut expected,target(13),paid_k);
    let mut c=config(&before);let hwm_delta=compound+splitdust+r.snapshot[21]+dust+conservative;c.n[1]+=hwm_delta;c.n[10]+=gross;c.n[11]+=paid_h;c.n[12]+=paid_t;c.n[13]+=paid_k;c.n[7]+=paid_k;c.n[15]+=compound;c.n[16]+=splitdust+r.snapshot[21]+dust+conservative;
    write_config(&mut expected,c.clone());let mut reward=before[&target(3)].data().to_vec();put64(&mut reward,60,paid_k);put64(&mut reward,68,paid_k);bytes(&mut expected,target(3),reward);
    let mut header=before[&target(1)].data().to_vec();header[11]=3;header[13]=1;round_cumulative(&mut header,15,0);
    for(j,n)in [r.settlement[0],r.settlement[1],net,paid_h,paid_t,paid_k,dust,paid,r.cumulative[14]-paid,conservative,paid_k,0,0,hwm_delta,c.n[1]].into_iter().enumerate(){round_settlement(&mut header,j,n);}bytes(&mut expected,target(1),header);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let settled=round(&after);assert_eq!(settled.state,3);assert_eq!(&settled.settlement[2..8],&[net,paid_h,paid_t,paid_k,dust,paid]);assert_eq!(settled.settlement[14],c.n[1]);
    pause_gate(&bank,"pending-integration",&governance,6,integrate(),&mut nonce);
    rollback(&bank,"integration-late-failure",vec![integrate(),failed_outer()],&mut nonce,Some(TOKEN));
    let(before,after)=success(&bank,"pending-integration",vec![integrate()],&mut nonce);let mut expected=before.clone();let floor=g.rent.minimum_balance(0);let physical=before[&target(9)].lamports()-floor;let escrow=before[&target(12)].lamports()-floor;
    assert_eq!(physical,SOL/5);debit(&mut expected,target(9),physical);debit(&mut expected,target(12),escrow);credit(&mut expected,target(10),physical+escrow);token_delta(&mut expected,target(15),-(SOL as i64/2));token_delta(&mut expected,target(14),SOL as i64/2);
    let mut c=config(&before);let(t,s,_)=pool_ratio(&before[&JITO_POOL]);let contribution=c.n[5]+value(c.n[4],t,s);c.n[1]+=contribution;c.n[2]=units(&expected[&target(14)]);c.n[3]=expected[&target(10)].lamports()-floor-c.n[6];c.n[4]=0;c.n[5]=0;c.n[9]+=contribution;assert!(c.n[3]+value(c.n[2],t,s)>=c.n[1]);write_config(&mut expected,c.clone());
    let mut idle=w.state_bytes()[1].clone();idle[22]=1;let summary=[0,bank.clock().unix_timestamp as u64,gross,paid,contribution,c.n[1],target_q,2,0,paid_k,0];for(i,n)in summary.into_iter().enumerate(){put64(&mut idle,23+i*8,n);}bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    rollback(&bank,"integration-replay",vec![integrate()],&mut nonce,None);
    set_pause(&bank,"earned-kif-pause",&governance[14],true,&mut nonce);
    let(before,after)=success(&bank,"earned-kif-claim",vec![claim(paid_k)],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(13),paid_k);credit(&mut expected,key(96),paid_k);let mut c=config(&before);c.n[7]-=paid_k;c.n[14]+=paid_k;write_config(&mut expected,c);let mut reward=before[&target(3)].data().to_vec();put64(&mut reward,60,0);put64(&mut reward,76,paid_k);bytes(&mut expected,target(3),reward);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    set_pause(&bank,"earned-kif-unpause",&governance[15],false,&mut nonce);
    emit(json!({"kind":"pause_profile_complete","status":"PASS","distinct_governance_actions":16,"synthetic_proposal_consumption":false,"pause_error":6035,"economic_blocks":9,"earned_kif_allowed":true,"direct_intake_reconciled":true}));
    emit(json!({"kind":"lifecycle_complete","status":"PASS","transactions":nonce,"legs":2,"epoch":bank.epoch(),"final_hwm":config(&after).n[1],"pending_sol":config(&after).n[5],"pending_tokens":config(&after).n[4],"kif_claimed":paid_k,"live_ready":false,"signature_verified":false,"actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","Stake5.1.0"]}));
}

// Compact repeated-cycle profile. The earlier delayed/pause/loss profiles above
// remain separate and unchanged. Only real production instructions change PIV
// economic state; exact synthetic Clock inputs are explicitly declared below.
// This compact fixture never leaves Bank slot one. Its original Closed(1)
// metadata entry is on the current registered Bank (Equal), not an ancestor.
// Observe the exact same identity after the first heartbeat and after all cycles;
// no cache entry, fork, account or runtime environment is changed here.
fn assert_cycle_cache(bank:&Bank,phase:&str){
    assert_eq!(bank.slot(),1);assert_eq!(bank.epoch(),0);
    let processor=bank.get_transaction_processor();let cache=processor.global_program_cache.read().unwrap();
    let graph=cache.fork_graph.as_ref().unwrap().upgrade().unwrap();let graph=graph.read().unwrap();
    let current=graph.get(1).expect("compact current Bank is registered");assert!(std::ptr::eq(current.as_ref(),bank));
    assert_eq!(graph.root(),0);assert_eq!(graph.highest_slot(),1);assert_eq!(cache.latest_root_slot,0);
    let ancestors=bank.proper_ancestors_set();assert_eq!(ancestors.len(),1);assert!(ancestors.contains(&0));
    assert_eq!(graph.ancestors().get(&1),Some(&ancestors));assert_eq!(graph.get(0).unwrap().slot(),0);
    let versions=cache.get_slot_versions_for_tests(&program_data(PROGRAM));assert_eq!(versions.len(),1);
    let entry=&versions[0];assert_eq!(format!("{:?}",entry.program),"ProgramCacheEntryType::Closed");
    assert_eq!(entry.deployment_slot,1);assert_eq!(entry.effective_slot,1);assert!(entry.program.get_environment().is_none());
    assert_eq!(entry.deployment_slot,bank.slot());assert!(!ancestors.contains(&entry.deployment_slot));
    emit(json!({"kind":"cycle_cache_registration","phase":phase,"slot":1,"epoch":0,"fork_root":0,"fork_highest":1,"cache_root_slot":0,
        "current_bank_registered":true,"registered_ancestors":[0],"programdata_key":program_data(PROGRAM).to_string(),
        "versions":1,"type":format!("{:?}",entry.program),"deployment_slot":1,"effective_slot":1,"environment_is_none":true,
        "derived_fork_relationship":"Equal","current_slot_visible":true,"ancestor_visible":false,"read_only":true}));
}
fn cycle_prepare()->Instruction{
    let mut a=base(&[0,1,2,3,5]);a.push(meta(target(2),false,false));
    for i in 3..9{a.push(meta(target(i),false,false));}a.push(meta(sysvar::clock::id(),false,false));
    piv(b"PIV1PD01",&[],a)
}
fn cycle_heartbeat(w:&World,index:u8)->Instruction{
    let mut ix=heartbeat(w);ix.data[9]=index;
    for i in 0..6{ix.accounts[2+i].is_writable=i==usize::from(index);}
    ix.accounts[9].pubkey=key(96-index);ix
}
fn cycle_clock(bank:&Bank,name:&str,timestamp:i64){
    let before=snapshot(bank,&format!("{name}-before"));let prior=bank.clock();assert!(timestamp>=prior.unix_timestamp);
    let capitalization=bank.capitalization();let mut next=prior.clone();next.unix_timestamp=timestamp;
    // Canonical pinned Bank test helper updates the real Clock account and its
    // syscall cache. This is synthetic time input, not elapsed wall-clock time.
    bank.set_sysvar_for_tests(&next);assert_eq!(bank.clock(),next);
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before.clone();
    let mut encoded=before[&sysvar::clock::id()].data().to_vec();assert_eq!(encoded.len(),40);
    encoded[32..40].copy_from_slice(&timestamp.to_le_bytes());bytes(&mut expected,sysvar::clock::id(),encoded);
    assert_eq!(after,expected);assert_eq!(bank.capitalization(),capitalization);
    emit(json!({"kind":"cycle_clock","case":name,"synthetic":true,"real_walltime":false,"prior_timestamp":prior.unix_timestamp,
        "timestamp":timestamp,"slot":bank.slot(),"epoch":bank.epoch(),"only_clock_timestamp_changed":true,"economic_accounts_unchanged":true}));
}
fn cycle_reject(bank:&Bank,name:&str,ix:Instruction,code:u32,nonce:&mut u32){
    let before=snapshot(bank,&format!("{name}-before"));let t=tx(bank,vec![ix],*nonce);*nonce+=1;
    let c=execute(bank,name,&t).unwrap();assert_eq!(c.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(code))));
    assert!(c.inner_instructions.as_ref().unwrap().iter().all(|inner|inner.is_empty()));
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);
    assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));
    assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);
    emit(json!({"kind":"cycle_rejection","case":name,"error":code,"no_cpi":true,"fee_only":true,"identical_replay_no_fee":true}));
}
fn cycle_activity(bank:&Bank,w:&World,index:u8,period:u64,name:&str,nonce:&mut u32){
    let(before,after)=success(bank,name,vec![cycle_heartbeat(w,index)],nonce);let mut expected=before.clone();
    let reward=target(3+usize::from(index));let mut b=before[&reward].data().to_vec();b[51]=1;put64(&mut b,52,period);bytes(&mut expected,reward,b);
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
}
fn cycle_header(w:&World,before:&Accounts,time:u64,slot:u64,epoch:u64,period:u64,bitmap:u8,count:u8)->Vec<u8>{
    let c=config(before);let(t,s,_)=pool_ratio(&before[&JITO_POOL]);let prior=before[&target(1)].data();
    assert_eq!(prior[11],0);assert_eq!(c.n[4],0);assert_eq!(c.n[5],2*SOL);assert_eq!(c.n[6],0);
    let historical=c.n[3]+value(c.n[2],t,s);assert_eq!(historical-c.n[1],1_900_000_000);
    let proposed=370_500_000;let outgoing=1_529_500_000;
    let mut b=w.state_bytes()[1][..14].to_vec();b[11]=2;append(&mut b,c.n[0]);
    b.push(prior[22]);if prior[22]==1{b.extend(&prior[23..111]);}else{assert_eq!(prior[22],0);}
    for n in [time,slot,epoch,c.n[1],c.n[2],c.n[3],historical,t,s,0,1,
        1_900_000_000,0,1_121_000_000,370_500_000,370_500_000,38_000_000,0,outgoing,2*SOL,outgoing,0,0,0,0,0,c.n[1]+proposed]{append(&mut b,n);}
    b.extend(1_u16.to_le_bytes());for i in 0..16{append(&mut b,if i==14||i==15{outgoing}else{0});}
    for k in [w.recipients[0],w.recipients[1],target(2)]{b.extend(k.as_ref());}append(&mut b,0);
    for i in 0..6{b.extend(key(96-i).as_ref());}b.extend([bitmap,count]);append(&mut b,period);append(&mut b,c.n[8]);
    append(&mut b,proposed);append(&mut b,c.n[1]+proposed);b.extend([0;13*8]);
    assert_eq!(b.len(),803+usize::from(prior[22])*88);b.resize(891,0);b
}
fn cycle_settlement_bytes(before:&Accounts,zero:u64,carry:u64,liability:u64)->Vec<u8>{
    let r=round(before);let mut b=before[&target(1)].data().to_vec();let shift=usize::from(b[22])*88;
    b[11]=3;b[13]=1;put64(&mut b,241+shift+15*8,0);
    let delta=370_500_000+zero;
    for(i,n)in [370_500_000,r.snapshot[3]+370_500_000,1_529_500_000,1_121_000_000,370_500_000,38_000_000,0,1_529_500_000,0,0,liability,carry,zero,delta,r.snapshot[3]+delta].into_iter().enumerate(){put64(&mut b,683+shift+i*8,n);}
    b
}
#[test]
fn repeated_cycles_production_lifecycle(){
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);
    assert!(path.is_absolute());assert_eq!(path.parent().unwrap().canonicalize().unwrap(),path.parent().unwrap());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(w,extras)=external_world();let g=genesis(&w,extras);let leader=SlotLeader{id:key(246),vote_address:key(247)};
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    let mut capability_accounts=Accounts::new();for feature in REQUIRED_FEATURES{capability_accounts.insert(feature,AccountSharedData::from(g.accounts[&feature].clone()));}
    for k in [STAKE,program_data(STAKE)]{capability_accounts.insert(k,AccountSharedData::from(g.accounts[&k].clone()));}
    assert_runtime_capabilities(&bank,"cycles-initial",&capability_accounts);
    emit(json!({"kind":"fixture","profile":"repeated-cycles","genesis_hash":g.hash().to_string(),"synthetic_external_pool":true,"synthetic_governance":true,
        "synthetic_clock":true,"heap_bytes":HEAP,"unsigned":true,"economic_piv_seeded":false}));
    let initial=snapshot(&bank,"cycles-initial");for i in 0..16{assert!(!initial.contains_key(&target(i)));}
    let(before,after)=success(&bank,"cycles-initialize",vec![w.outer.clone()],&mut nonce);let mut expected=before.clone();let states=w.state_bytes();
    for i in 0..16{let d=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};expected.insert(target(i),account(World::target_owner(i),w.target_balance(i),d));}
    debit(&mut expected,w.roles[w.payer].key,w.shortfall());expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    assert_eq!(u64at(&config(&after).tail,0),0,"fixed KIF anchor");
    let(before,after)=success(&bank,"cycles-intake",vec![deposit_sol(SOL),deposit_token(19*SOL)],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,key(220),SOL);credit(&mut expected,target(9),SOL);token_delta(&mut expected,key(221),-(19*SOL as i64));token_delta(&mut expected,target(15),19*SOL as i64);
    let mut c=config(&before);c.n[4]=19*SOL;c.n[5]=SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"cycles-bootstrap",vec![bootstrap()],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(9),SOL);credit(&mut expected,target(10),SOL);token_delta(&mut expected,target(15),-(19*SOL as i64));token_delta(&mut expected,target(14),19*SOL as i64);
    let mut c=config(&before);c.n[1]=20*SOL;c.n[2]=19*SOL;c.n[3]=SOL;c.n[4]=0;c.n[5]=0;c.n[9]=20*SOL;
    write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let floor=g.rent.minimum_balance(0);let mut final_accounts=after;
    for cycle in 0..3_u64{
        let prefix=format!("cycle-{cycle}");let timestamp=[1_728_000,2_592_000,5_184_000][cycle as usize];
        let(before,after)=success(&bank,&format!("{prefix}-yield-and-pending"),vec![solana_system_interface::instruction::transfer(&key(220),&key(202),100*SOL),update_pool(),deposit_sol(2*SOL)],&mut nonce);
        let mut expected=before.clone();debit(&mut expected,key(220),102*SOL);credit(&mut expected,key(202),100*SOL);credit(&mut expected,target(9),2*SOL);
        let(t,s,e)=pool_ratio(&before[&JITO_POOL]);assert_eq!((s,e),(1000*SOL,0));let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t+100*SOL);bytes(&mut expected,JITO_POOL,pool);
        let mut c=config(&before);c.n[5]+=2*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        if cycle==1{
            cycle_clock(&bank,"cycle-cadence-clock-before",timestamp-1);
            cycle_reject(&bank,"cycle-cadence-before",cycle_prepare(),6038,&mut nonce);
        }
        cycle_clock(&bank,&format!("{prefix}-time"),timestamp);
        if cycle==2{for index in 0..3{cycle_activity(&bank,&w,index,2,&format!("{prefix}-heartbeat-{index}"),&mut nonce);}}
        if cycle==0{rollback(&bank,"cycle-prepare-late-failure",vec![cycle_prepare(),failed_outer()],&mut nonce,Some(PROGRAM));}
        let(before,after)=success(&bank,&format!("{prefix}-prepare"),vec![cycle_prepare()],&mut nonce);let mut expected=before.clone();
        debit(&mut expected,target(9),1_529_500_000);credit(&mut expected,target(12),1_529_500_000);
        let mut c=config(&before);c.prepared=Some(timestamp as u64);c.n[0]+=1;write_config(&mut expected,c);
        bytes(&mut expected,target(1),cycle_header(&w,&before,timestamp as u64,bank.slot(),0,cycle,if cycle==2{7}else{0},if cycle==2{3}else{0}));
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);assert_eq!(round(&after).seq,cycle);
        if cycle==0{
            cycle_reject(&bank,"cycle-already-active",cycle_prepare(),6034,&mut nonce);
            // Activity after the frozen zero-active snapshot cannot earn retroactively.
            cycle_activity(&bank,&w,0,0,"cycle-late-heartbeat",&mut nonce);
            assert_cycle_cache(&bank,"cycles-after-first-heartbeat");
            cycle_clock(&bank,"cycle-delayed-settlement",timestamp+86_400);
        }
        if cycle==2{cycle_activity(&bank,&w,3,2,"cycle-active-late-heartbeat",&mut nonce);}
        if cycle==1{rollback(&bank,"cycle-settlement-late-failure",vec![settle(&w),failed_outer()],&mut nonce,Some(PROGRAM));}
        let(before,after)=success(&bank,&format!("{prefix}-settle"),vec![settle(&w)],&mut nonce);let mut expected=before.clone();
        let zero=[19_000_000,28_500_000,0][cycle as usize];let carry=[19_000_000,28_500_000,2][cycle as usize];let liability=if cycle==2{66_499_998}else{0};
        debit(&mut expected,target(12),1_529_500_000);credit(&mut expected,w.recipients[0],1_121_000_000);credit(&mut expected,w.recipients[1],370_500_000);
        credit(&mut expected,target(13),38_000_000);debit(&mut expected,target(13),zero);credit(&mut expected,target(10),zero);
        let mut c=config(&before);c.n[1]+=370_500_000+zero;c.n[7]+=liability;c.n[8]=carry;c.n[10]+=1_900_000_000;c.n[11]+=1_121_000_000;c.n[12]+=370_500_000;c.n[13]+=liability;c.n[15]+=370_500_000;c.n[17]+=zero;
        write_config(&mut expected,c);bytes(&mut expected,target(1),cycle_settlement_bytes(&before,zero,carry,liability));
        if cycle==2{for index in 0..3{let k=target(3+index);let mut b=before[&k].data().to_vec();put64(&mut b,60,22_166_666);put64(&mut b,68,22_166_666);bytes(&mut expected,k,b);}}
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        assert_eq!(config(&after).prepared,Some(timestamp as u64),"settlement never restarts cadence");
        if cycle==2{rollback(&bank,"cycle-integration-late-failure",vec![integrate(),failed_outer()],&mut nonce,Some(PROGRAM));}
        let(before,after)=success(&bank,&format!("{prefix}-integrate"),vec![integrate()],&mut nonce);let mut expected=before.clone();
        assert_eq!(before[&target(9)].lamports()-floor,470_500_000);assert_eq!(before[&target(12)].lamports(),floor);
        debit(&mut expected,target(9),470_500_000);credit(&mut expected,target(10),470_500_000);
        let mut c=config(&before);c.n[1]+=2*SOL;c.n[3]=expected[&target(10)].lamports()-floor;c.n[5]=0;c.n[9]+=2*SOL;write_config(&mut expected,c.clone());
        let mut idle=w.state_bytes()[1].clone();idle[22]=1;
        for(i,n)in [cycle,bank.clock().unix_timestamp as u64,1_900_000_000,1_529_500_000,2*SOL,c.n[1],0,0,0,liability,carry].into_iter().enumerate(){put64(&mut idle,23+i*8,n);}
        bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        assert_eq!(c.n[1],[22_389_500_000,24_788_500_000,27_159_000_000][cycle as usize]);
        assert_eq!(c.n[3]+value(c.n[2],(1100+100*cycle)*SOL,1000*SOL),c.n[1]);
        assert_eq!(after[&target(13)].lamports()-floor,c.n[7]+c.n[8]);
        for index in 0..6{assert_eq!(u64at(after[&target(3+index)].data(),60),if cycle==2&&index<3{22_166_666}else{0});}
        emit(json!({"kind":"cycle_complete","sequence":cycle,"period":cycle,"prepared_at":timestamp,"completed_at":bank.clock().unix_timestamp,
            "active_count":if cycle==2{3}else{0},"gross":1_900_000_000,"kif_current":38_000_000,"kif_carry_input":([0,19_000_000,28_500_000][cycle as usize]),
            "kif_zero_compound":zero,"kif_carry_next":carry,"new_liability":liability,"hwm":c.n[1],"pending_sol":c.n[5],"pending_tokens":c.n[4],"full_account_oracle":true}));
        final_accounts=after;
    }
    let c=config(&final_accounts);assert_eq!(c.n,[3,27_159_000_000,19*SOL,2_459_000_000,0,0,0,66_499_998,2,26*SOL,5_700_000_000,3_363_000_000,1_111_500_000,66_499_998,0,1_111_500_000,0,47_500_000,0]);
    assert_eq!(c.prepared,Some(5_184_000));assert_eq!(c.insufficient,None);assert_eq!(round(&final_accounts).state,0);
    assert_eq!(final_accounts[&target(11)],account(system_program::id(),floor,vec![]));
    assert_runtime_capabilities(&bank,"cycles-final",&capability_accounts);assert_cycle_cache(&bank,"cycles-final");
    emit(json!({"kind":"repeated_cycles_complete","status":"PASS","transactions":nonce,"rounds":3,"periods":[0,1,2],"active_counts":[0,0,3],"final_hwm":c.n[1],
        "pending_sol":0,"pending_tokens":0,"kif_carry":2,"kif_liability":66_499_998,"zero_active_compound":47_500_000,"cadence_seconds":864_000,
        "cadence_error":6038,"active_round_error":6034,"synthetic_clock":true,"real_walltime":false,"live_ready":false,"signature_verified":false,
        "actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","synthetic-caller"],
        "loaded_programs":["PIV1","synthetic-caller","Token8.0.0","SPLpool2.0.3","Stake5.1.0"],"stake_executed":false}));
}

// Normal valid-insufficiency timing profile. Existing profiles above are an exact
// retained prefix. No economic PIV state is seeded or changed outside its ABI.
fn insuff_base64(payload:&[u8])->String{
    let alphabet=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";let mut out=String::new();
    for chunk in payload.chunks(3){let mut word=u32::from(chunk[0])<<16;
        if chunk.len()>1{word|=u32::from(chunk[1])<<8;}if chunk.len()>2{word|=u32::from(chunk[2]);}
        for (index,shift) in [18,12,6,0].into_iter().enumerate(){out.push(if index>chunk.len(){'='}else{alphabet[((word>>shift)&63) as usize] as char});}}
    out
}
fn insuff_attempt(bank:&Bank,name:&str,ix:Instruction,error:Option<InstructionError>,query:bool,nonce:&mut u32){
    let before=snapshot(bank,&format!("{name}-before"));let t=tx(bank,vec![ix],*nonce);*nonce+=1;
    let c=execute(bank,name,&t).unwrap();
    assert_eq!(c.status,error.clone().map_or(Ok(()),|error|Err(TransactionError::InstructionError(2,error))));
    let calls=c.inner_instructions.as_ref().unwrap().iter().flat_map(|calls|calls.iter()).collect::<Vec<_>>();
    assert_eq!(calls.len(),usize::from(query));
    if query{let call=&calls[0].instruction;assert_eq!(t.message.account_keys[call.program_id_index as usize],STAKE);
        assert_eq!(call.data,13_u32.to_le_bytes());assert!(call.accounts.is_empty());
        let returned=format!("Program return: {STAKE} {}",insuff_base64(&SOL.to_le_bytes()));
        assert_eq!(c.log_messages.as_ref().unwrap().iter().filter(|line|**line==returned).count(),1);}
    let events=c.log_messages.as_ref().unwrap().iter().filter(|line|line.starts_with("Program data: ")).collect::<Vec<_>>();
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before.clone();
    if error.is_none(){
        assert!(query);assert_eq!(config(&before).prepared,Some(864_000));assert_eq!(round(&before).state,0);
        let time=bank.clock().unix_timestamp as u64;let mut next=config(&before);next.insufficient=Some(time);write_config(&mut expected,next);
        let mut event=Sha256::digest(b"event:DistributionPreparationInsufficient")[..8].to_vec();event.extend(target(0).as_ref());
        for n in [time,665_000_000,869_565_218]{append(&mut event,n);}assert_eq!(event.len(),64);
        assert_eq!(events.len(),1);assert_eq!(events[0],&format!("Program data: {}",insuff_base64(&event)));
        emit(json!({"kind":"valid_insufficiency_event","case":name,"attempted_at":time,"target":665_000_000,
            "minimum":869_565_218,"event_data_hex":hex(&event),"config_only":true,"prepared_at":864_000,"round_idle":true}));
    }else{assert!(events.is_empty());}
    debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);
    assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));
    assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);
    emit(json!({"kind":"insufficiency_attempt","case":name,"status":error.map_or("Ok".to_owned(),|error|format!("{error:?}")),
        "timestamp":bank.clock().unix_timestamp,"minimum_query_cpis":usize::from(query),"economic_cpis":0,
        "full_account_oracle":true,"identical_replay_no_fee":true,"prepared_at":config(&after).prepared,
        "insufficient_at":config(&after).insufficient}));
}
fn insuff_yield(bank:&Bank,name:&str,reserve:u64,pending:u64,nonce:&mut u32){
    let mut ixs=vec![solana_system_interface::instruction::transfer(&key(220),&key(202),reserve),update_pool()];
    if pending!=0{ixs.push(deposit_sol(pending));}
    let(before,after)=success(bank,name,ixs,nonce);let mut expected=before.clone();debit(&mut expected,key(220),reserve+pending);
    credit(&mut expected,key(202),reserve);let(t,s,e)=pool_ratio(&before[&JITO_POOL]);assert_eq!((s,e),(1000*SOL,0));
    let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t+reserve);bytes(&mut expected,JITO_POOL,pool);
    if pending!=0{credit(&mut expected,target(9),pending);let mut c=config(&before);c.n[5]+=pending;write_config(&mut expected,c);}
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    emit(json!({"kind":"insufficiency_yield_input","case":name,"external_reserve_transfer":reserve,"explicit_pending_sol":pending,
        "pool_total":t+reserve,"pool_supply":s,"real_pool_update":true,"live_yield_proof":false,"full_account_oracle":true}));
}
fn insuff_ready_bytes(w:&World,before:&Accounts)->Vec<u8>{
    let prior=before[&target(1)].data();assert_eq!(prior[11],0);assert_eq!(prior[22],1);
    let mut b=w.state_bytes()[1][..14].to_vec();b[11]=1;append(&mut b,1);b.push(1);b.extend(&prior[23..111]);
    for n in [1_814_401,1,0,22_389_500_000,19*SOL,1_489_500_000,24_289_500_000,1200*SOL,1000*SOL,0,1,
        1_900_000_000,0,1_121_000_000,370_500_000,370_500_000,38_000_000,0,1_529_500_000,1,1,0,
        1_274_583_333,833_333_334,1,1_529_347_049,22_760_000_000]{append(&mut b,n);}
    b.extend(1_u16.to_le_bytes());for i in 0..16{append(&mut b,if i==14{1}else if i==15{1_529_500_000}else{0});}
    for k in [w.recipients[0],w.recipients[1],target(2)]{b.extend(k.as_ref());}append(&mut b,0);
    for i in 0..6{b.extend(key(96-i).as_ref());}b.extend([1,1]);append(&mut b,0);append(&mut b,19_000_000);
    append(&mut b,370_500_000);append(&mut b,22_760_000_000);b.extend([0;13*8]);assert_eq!(b.len(),891);b
}
#[test]
fn valid_insufficiency_production_lifecycle(){
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);
    assert!(path.is_absolute());assert_eq!(path.parent().unwrap().canonicalize().unwrap(),path.parent().unwrap());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(w,extras)=external_world();let g=genesis(&w,extras);let leader=SlotLeader{id:key(246),vote_address:key(247)};
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    let mut capability_accounts=Accounts::new();for feature in REQUIRED_FEATURES{capability_accounts.insert(feature,AccountSharedData::from(g.accounts[&feature].clone()));}
    for k in [STAKE,program_data(STAKE)]{capability_accounts.insert(k,AccountSharedData::from(g.accounts[&k].clone()));}
    assert_runtime_capabilities(&bank,"insufficiency-initial",&capability_accounts);
    emit(json!({"kind":"fixture","profile":"valid-insufficiency","genesis_hash":g.hash().to_string(),"synthetic_external_pool":true,"synthetic_governance":true,
        "synthetic_clock":true,"heap_bytes":HEAP,"unsigned":true,"economic_piv_seeded":false}));
    let initial=snapshot(&bank,"insufficiency-initial");for i in 0..16{assert!(!initial.contains_key(&target(i)));}
    let(before,after)=success(&bank,"insufficiency-initialize",vec![w.outer.clone()],&mut nonce);let mut expected=before.clone();let states=w.state_bytes();
    for i in 0..16{let d=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};expected.insert(target(i),account(World::target_owner(i),w.target_balance(i),d));}
    debit(&mut expected,w.roles[w.payer].key,w.shortfall());expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"insufficiency-intake",vec![deposit_sol(SOL),deposit_token(19*SOL),
        solana_system_interface::instruction::transfer(&key(220),&target(11),50_000_000)],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,key(220),SOL+50_000_000);credit(&mut expected,target(9),SOL);credit(&mut expected,target(11),50_000_000);
    token_delta(&mut expected,key(221),-(19*SOL as i64));token_delta(&mut expected,target(15),19*SOL as i64);
    let mut c=config(&before);c.n[4]=19*SOL;c.n[5]=SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"insufficiency-bootstrap",vec![bootstrap()],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(9),SOL);credit(&mut expected,target(10),SOL);token_delta(&mut expected,target(15),-(19*SOL as i64));token_delta(&mut expected,target(14),19*SOL as i64);
    let mut c=config(&before);c.n[1]=20*SOL;c.n[2]=19*SOL;c.n[3]=SOL;c.n[4]=0;c.n[5]=0;c.n[9]=20*SOL;
    write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    insuff_yield(&bank,"insufficiency-primer-yield",100*SOL,2*SOL,&mut nonce);cycle_clock(&bank,"insufficiency-primer-time",864_000);
    let(before,after)=success(&bank,"insufficiency-primer-prepare",vec![cycle_prepare()],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(9),1_529_500_000);credit(&mut expected,target(12),1_529_500_000);
    let mut c=config(&before);c.prepared=Some(864_000);c.n[0]=1;write_config(&mut expected,c);
    bytes(&mut expected,target(1),cycle_header(&w,&before,864_000,1,0,0,0,0));expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    cycle_activity(&bank,&w,0,0,"insufficiency-late-heartbeat",&mut nonce);assert_cycle_cache(&bank,"insufficiency-after-heartbeat");
    let(before,after)=success(&bank,"insufficiency-primer-settle",vec![settle(&w)],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(12),1_529_500_000);credit(&mut expected,w.recipients[0],1_121_000_000);credit(&mut expected,w.recipients[1],370_500_000);
    credit(&mut expected,target(13),19_000_000);credit(&mut expected,target(10),19_000_000);
    let mut c=config(&before);c.n[1]+=389_500_000;c.n[8]=19_000_000;c.n[10]+=1_900_000_000;c.n[11]+=1_121_000_000;c.n[12]+=370_500_000;c.n[15]+=370_500_000;c.n[17]+=19_000_000;
    write_config(&mut expected,c);bytes(&mut expected,target(1),cycle_settlement_bytes(&before,19_000_000,19_000_000,0));expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"insufficiency-primer-integrate",vec![integrate()],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(9),470_500_000);credit(&mut expected,target(10),470_500_000);
    let mut c=config(&before);c.n[1]=22_389_500_000;c.n[3]=1_489_500_000;c.n[5]=0;c.n[9]=22*SOL;write_config(&mut expected,c);
    let mut idle=w.state_bytes()[1].clone();idle[22]=1;
    for(i,n)in [0,864_000,1_900_000_000,1_529_500_000,2*SOL,22_389_500_000,0,0,0,0,19_000_000].into_iter().enumerate(){put64(&mut idle,23+i*8,n);}
    bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    insuff_yield(&bank,"insufficiency-small-yield",50*SOL,0,&mut nonce);
    cycle_clock(&bank,"insufficiency-cadence-before",1_727_999);
    insuff_attempt(&bank,"insufficiency-ten-day-reject",prepare(),Some(InstructionError::Custom(6038)),false,&mut nonce);
    cycle_clock(&bank,"insufficiency-first-time",1_728_000);
    let mut malformed=prepare();malformed.data[8]=2;
    insuff_attempt(&bank,"insufficiency-malformed-initial",malformed.clone(),Some(InstructionError::InvalidInstructionData),false,&mut nonce);
    insuff_attempt(&bank,"insufficiency-first",prepare(),None,true,&mut nonce);
    insuff_attempt(&bank,"insufficiency-immediate",prepare(),Some(InstructionError::Custom(6039)),true,&mut nonce);
    cycle_clock(&bank,"insufficiency-before-retry",1_814_399);
    insuff_attempt(&bank,"insufficiency-before-boundary",prepare(),Some(InstructionError::Custom(6039)),true,&mut nonce);
    cycle_clock(&bank,"insufficiency-at-retry",1_814_400);
    insuff_attempt(&bank,"insufficiency-malformed-boundary",malformed,Some(InstructionError::InvalidInstructionData),false,&mut nonce);
    insuff_attempt(&bank,"insufficiency-exact-retry",prepare(),None,true,&mut nonce);
    // One normal pending lamport makes the sufficient target's independently
    // rounded residual exactly cover HWM; never weaken the partition-floor guard.
    insuff_yield(&bank,"insufficiency-sufficient-yield",50*SOL,1,&mut nonce);
    cycle_clock(&bank,"insufficiency-sufficient-time",1_814_401);
    let(before,after)=success(&bank,"insufficiency-sufficient-prepare",vec![prepare()],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(9),1);credit(&mut expected,target(12),1);let mut c=config(&before);c.prepared=Some(1_814_401);c.n[0]=2;
    write_config(&mut expected,c);bytes(&mut expected,target(1),insuff_ready_bytes(&w,&before));expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let c=config(&after);assert_eq!(c.n,[2,22_389_500_000,19*SOL,1_489_500_000,0,1,0,0,19_000_000,22*SOL,1_900_000_000,1_121_000_000,370_500_000,0,0,370_500_000,0,19_000_000,0]);
    assert_eq!(c.insufficient,Some(1_814_400));assert_eq!(round(&after).state,1);assert_eq!(round(&after).seq,1);
    assert_eq!(after[&target(11)].lamports(),g.rent.minimum_balance(0)+50_000_000);
    assert!(after.keys().all(|key|![leg(0),leg(1),stake(0),stake(1)].contains(key)));
    assert_runtime_capabilities(&bank,"insufficiency-final",&capability_accounts);assert_cycle_cache(&bank,"insufficiency-final");
    emit(json!({"kind":"valid_insufficiency_complete","status":"PASS","transactions":nonce,"completed_rounds":1,"final_round_state":1,
        "final_sequence":1,"next_sequence":2,"prepared_at":1_814_401,"insufficient_at":1_814_400,"prior_prepared_at":864_000,
        "retry_seconds":86_400,"cadence_seconds":864_000,"insufficiency_target":665_000_000,"insufficiency_minimum":869_565_218,
        "sufficient_target":1_274_583_333,"sufficient_minimum":833_333_334,"round_minimum":1_529_347_049,
        "final_hwm":22_389_500_000_u64,"proposed_hwm":22_760_000_000_u64,"pending_sol":1,"pending_tokens":0,"escrow":1,"kif_carry":19_000_000,
        "withdrawal_legs_created":0,"stake_minimum":SOL,"synthetic_clock":true,"real_walltime":false,"live_ready":false,"signature_verified":false,
        "actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","Stake5.1.0","synthetic-caller"]}));
}

// Isolated P-035 functional profile. Existing source above remains unchanged.
// Abstract reward observation: paired native/delegation growth before cooldown.
// This is not inflation execution, a donation, or a claimed vote-credit history.
fn external_cooldown_reward(bank:&Bank)->Accounts{
    let before=snapshot(bank,"external-cooldown-reward-before");let capitalization=bank.capitalization();
    assert_eq!(bank.epoch(),0);assert_eq!(u64at(before[&stake(0)].data(),156),5*SOL);
    assert_eq!(before[&stake(0)].lamports(),5*SOL+STAKE_RENT);assert_eq!(before[&stake(0)].owner(),&STAKE);
    let mut expected=before.clone();debit(&mut expected,key(220),10_000);credit(&mut expected,stake(0),10_000);
    let mut data=before[&stake(0)].data().to_vec();put64(&mut data,156,5*SOL+10_000);bytes(&mut expected,stake(0),data);
    let stake_key=stake(0);let donor=key(220);
    // Pinned Bank::store_accounts updates its StakesCache from these same bytes.
    bank.store_accounts((bank.slot(),&[(&stake_key,&expected[&stake_key]),(&donor,&expected[&donor])][..]),None);
    let after=snapshot(bank,"external-cooldown-reward-after");assert_eq!(after,expected);
    assert_eq!(bank.capitalization(),capitalization);
    assert_eq!(before.values().map(|a|u128::from(a.lamports())).sum::<u128>(),after.values().map(|a|u128::from(a.lamports())).sum::<u128>());
    emit(json!({"kind":"external_cooldown_reward","synthetic":true,"inflation_executed":false,"credits_observed_unchanged":true,
        "lamports":10_000,"delegation_increment":10_000,"donor_debit":10_000,"epoch":0,"before_cooldown":true,
        "original_delegated":5_000_000_000_u64,"updated_delegated":5_000_010_000_u64,"stake_rent":STAKE_RENT,
        "all_piv_accounts_unchanged":true,"capitalization_unchanged":true,"full_account_oracle":true}));after
}
fn assert_reward_finalization(before:&Accounts,after:&Accounts){
    let native=5_000_010_000_u64;assert_eq!(before[&stake(0)].lamports(),native+STAKE_RENT);
    assert_eq!(u64at(before[&stake(0)].data(),156),native);let metadata=before[&leg(0)].lamports();assert_eq!(metadata,2_721_360);
    let prior=round(before);let mut expected=before.clone();expected.remove(&stake(0));expected.remove(&leg(0));
    credit(&mut expected,target(12),native);credit(&mut expected,target(11),STAKE_RENT+metadata);
    let mut header=before[&target(1)].data().to_vec();header[11]=2;
    for(j,delta)in[(5,5*SOL),(6,native+STAKE_RENT),(7,STAKE_RENT),(8,metadata),(9,10_000),(13,1),(14,native)]{round_cumulative(&mut header,j,prior.cumulative[j]+delta);}
    bytes(&mut expected,target(1),header);expect_fee(&mut expected,before,after);assert_eq!(*after,expected);
    emit(json!({"kind":"cooldown_reward_finalized","epoch":14,"reward":10_000,"original_total":8_608_636_361_u64,
        "recovered_stake_rent":4_565_760,"recovered_metadata_rent":5_442_720,"fixed_snapshot_unchanged":true,"full_account_oracle":true}));
}
fn reward_next_header(w:&World,before:&Accounts,bank:&Bank)->Vec<u8>{
    let prior=before[&target(1)].data();assert_eq!(prior[11],0);assert_eq!(prior[22],1);
    let mut b=w.state_bytes()[1][..14].to_vec();b[11]=2;append(&mut b,1);b.push(1);b.extend(&prior[23..111]);
    for n in [2_592_000,bank.slot(),14,121_955_000_003,111_608_750_001,200_000_002,121_955_000_003,
        1_191_391_363_642,1_092_108_750_001,0,1,10_000,10_000,5900,1950,1950,200,0,8050,0,0,0,0,0,0,0,121_955_001_953]{append(&mut b,n);}
    b.extend(1_u16.to_le_bytes());for i in 0..16{append(&mut b,if i==14||i==15{8050}else{0});}
    for k in [w.recipients[0],w.recipients[1],target(2)]{b.extend(k.as_ref());}append(&mut b,0);
    for i in 0..6{b.extend(key(96-i).as_ref());}b.extend([1,1]);append(&mut b,1);append(&mut b,0);
    append(&mut b,1950);append(&mut b,121_955_001_953);b.extend([0;13*8]);assert_eq!(b.len(),891);b
}
#[test]
fn cooldown_reward_production_lifecycle(){
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);
    assert!(path.is_absolute());assert_eq!(path.parent().unwrap().canonicalize().unwrap(),path.parent().unwrap());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(w,extras)=external_world();let g=genesis(&w,extras);let leader=SlotLeader{id:key(246),vote_address:key(247)};
    // Bank genesis stores these canonical account fields unchanged; retain the
    // helper's complete account (including rent_epoch) as the independent oracle.
    let mut capability_accounts=Accounts::new();
    for feature in REQUIRED_FEATURES{
        let account=AccountSharedData::from(g.accounts[&feature].clone());
        assert_eq!(account.owner(),&solana_sdk_ids::feature::id());assert!(!account.executable());
        assert_eq!(account.lamports(),g.rent.minimum_balance(account.data().len()).max(1));
        capability_accounts.insert(feature,account);
    }
    for key in [STAKE,program_data(STAKE)]{capability_accounts.insert(key,AccountSharedData::from(g.accounts[&key].clone()));}
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    assert_runtime_capabilities(&root,"root",&capability_accounts);
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let mut bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    assert_runtime_capabilities(&bank,"initial-child",&capability_accounts);
    emit(json!({"kind":"fixture","genesis_hash":g.hash().to_string(),"synthetic_external_pool":true,"synthetic_governance":true,"real_token":"8.0.0","real_pool":"2.0.3","real_stake":"5.1.0","heap_bytes":HEAP,"unsigned":true,"economic_piv_seeded":false}));
    let initial=snapshot(&bank,"initial");for i in 0..16{assert!(!initial.contains_key(&target(i)));}
    let epoch_rewards=&initial[&sysvar::epoch_rewards::id()];
    assert_eq!(epoch_rewards,&account(sysvar::id(),g.rent.minimum_balance(81),vec![0;81]));
    emit(json!({"kind":"epoch_rewards_genesis","source":"pinned runtime genesis helper","bytes":81,"active":false,"helper_activates_features":false}));
    let(before,after)=success(&bank,"initialize",vec![w.outer.clone()],&mut nonce);
    let mut expected=before.clone();let states=w.state_bytes();for i in 0..16{let data=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};expected.insert(target(i),account(World::target_owner(i),w.target_balance(i),data));}
    debit(&mut expected,w.roles[w.payer].key,w.shortfall());expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let funding=solana_system_interface::instruction::transfer(&key(220),&target(11),50_000_000);
    let(before,after)=success(&bank,"fund-operations",vec![funding],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),50_000_000);credit(&mut expected,target(11),50_000_000);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"intake-sol",vec![deposit_sol(100*SOL)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),100*SOL);credit(&mut expected,target(9),100*SOL);let mut c=config(&before);c.n[5]+=100*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"intake-jito",vec![deposit_token(19*SOL)],&mut nonce);let mut expected=before.clone();token_delta(&mut expected,key(221),-((19*SOL) as i64));token_delta(&mut expected,target(15),(19*SOL) as i64);let mut c=config(&before);c.n[4]+=19*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"bootstrap",vec![bootstrap()],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(9),100*SOL);credit(&mut expected,target(10),100*SOL);token_delta(&mut expected,target(15),-(19*SOL as i64));token_delta(&mut expected,target(14),19*SOL as i64);let mut c=config(&before);c.n[1]=119*SOL;c.n[2]=19*SOL;c.n[3]=100*SOL;c.n[4]=0;c.n[5]=0;c.n[9]=119*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"principal-stake",vec![principal_deposit(100*SOL)],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(10),100*SOL);credit(&mut expected,key(202),100*SOL);token_delta(&mut expected,target(14),100*SOL as i64);
    let mut p=before[&JITO_POOL].data().to_vec();put64(&mut p,258,1100*SOL);put64(&mut p,266,1100*SOL);bytes(&mut expected,JITO_POOL,p);let mut mint=before[&JITO_MINT].data().to_vec();put64(&mut mint,36,1100*SOL);bytes(&mut expected,JITO_MINT,mint);let mut c=config(&before);c.n[2]=119*SOL;c.n[3]=0;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    // An external reserve donation followed by the actual SPL update changes
    // official pool value. This is a local yield stimulus, not inflation proof.
    let(before,after)=success(&bank,"external-yield-stimulus",vec![solana_system_interface::instruction::transfer(&key(220),&key(202),100*SOL),update_pool()],&mut nonce);
    let mut expected=before.clone();debit(&mut expected,key(220),100*SOL);credit(&mut expected,key(202),100*SOL);
    let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,1200*SOL);bytes(&mut expected,JITO_POOL,pool);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"guardian-heartbeat",vec![heartbeat(&w)],&mut nonce);let mut expected=before.clone();let mut reward=before[&target(3)].data().to_vec();reward[51]=1;put64(&mut reward,52,0);bytes(&mut expected,target(3),reward);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"pending-before-snapshot",vec![deposit_sol(SOL/10)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),SOL/10);credit(&mut expected,target(9),SOL/10);let mut c=config(&before);c.n[5]+=SOL/10;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"prepare-withdrawal",vec![prepare()],&mut nonce);let r=round(&after);assert_eq!(r.state,1);assert_eq!(r.seq,0);let gross=value(119*SOL,1200*SOL,1100*SOL)-119*SOL;
    assert_eq!(r.snapshot[11],gross);let htfp=value(gross,5900,10000);let team=value(gross,1950,10000);let kif=value(gross,200,10000);let compound=value(gross,1950,10000);let splitdust=gross-htfp-team-kif-compound;let outgoing=htfp+team+kif;
    assert_eq!(&r.snapshot[13..19],&[htfp,compound,team,kif,splitdust,outgoing]);assert_eq!(r.snapshot[20],SOL/10);
    let budget=outgoing-SOL/10;let target_q=(((u128::from(budget)+1)*u128::from(1100*SOL)-1)/u128::from(1200*SOL)) as u64;assert_eq!(r.snapshot[22],target_q);assert!(value(target_q,1200*SOL,1100*SOL)>5*SOL+SOL);
    let mut expected=before.clone();debit(&mut expected,target(9),SOL/10);credit(&mut expected,target(12),SOL/10);let mut c=config(&before);c.prepared=Some(bank.clock().unix_timestamp as u64);c.n[0]=1;write_config(&mut expected,c);bytes(&mut expected,target(1),prepared_bytes(&w,bank.clock().unix_timestamp as u64,bank.slot(),bank.epoch(),gross,target_q));expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"pending-after-snapshot",vec![deposit_sol(SOL/5),deposit_token(SOL/2)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),SOL/5);credit(&mut expected,target(9),SOL/5);token_delta(&mut expected,key(221),-(SOL as i64/2));token_delta(&mut expected,target(15),SOL as i64/2);let mut c=config(&before);c.n[5]+=SOL/5;c.n[4]+=SOL/2;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    for i in 0..2{
        let(before,after)=success(&bank,&format!("leg-{i}"),vec![initiate(i)],&mut nonce);let prior=round(&before);let r=round(&after);let(t,s,_)=pool_ratio(&before[&JITO_POOL]);
        let maximum=((((5*SOL) as u128+1)*u128::from(s)-1)/u128::from(t)) as u64;let q=(target_q-prior.cumulative[0]).min(maximum);let native=value(q,t,s);assert!(native>=SOL);
        assert_eq!(r.cumulative[0],prior.cumulative[0]+q);assert_eq!(r.cumulative[2],prior.cumulative[2]+q);assert_eq!(r.cumulative[4],prior.cumulative[4]+native);assert_eq!(r.cumulative[12],i+1);
        assert_eq!(units(&before[&target(14)])-units(&after[&target(14)]),q);assert_eq!(pool_ratio(&after[&JITO_POOL]),(t-native,s-q,bank.epoch()));
        assert_eq!(before[&source(i as u8)].lamports()-after[&source(i as u8)].lamports(),native);assert_eq!(after[&stake(i)].lamports(),native+STAKE_RENT);
        assert_eq!(u64at(after[&stake(i)].data(),172),bank.epoch());assert_eq!(before[&target(0)],after[&target(0)]);
        let mut expected=before.clone();debit(&mut expected,source(i as u8),native);
        let mut source_data=before[&source(i as u8)].data().to_vec();put64(&mut source_data,156,6*SOL-native);bytes(&mut expected,source(i as u8),source_data);
        let mut destination=stake_state(Some(key(210+i as u8)),native);destination[12..44].copy_from_slice(authority().as_ref());destination[44..76].copy_from_slice(authority().as_ref());put64(&mut destination,172,bank.epoch());
        expected.insert(stake(i),account(STAKE,native+STAKE_RENT,destination));let metadata_rent=g.rent.minimum_balance(LEG_SIZE);
        expected.insert(leg(i),account(PROGRAM,metadata_rent,leg_bytes(i,bank.epoch(),t,s,q,native,prior.snapshot[23])));debit(&mut expected,target(11),STAKE_RENT+metadata_rent);
        token_delta(&mut expected,target(14),-(q as i64));let mut mint=before[&JITO_MINT].data().to_vec();let next_supply=u64at(&mint,36)-q;put64(&mut mint,36,next_supply);bytes(&mut expected,JITO_MINT,mint);
        let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t-native);put64(&mut pool,266,s-q);bytes(&mut expected,JITO_POOL,pool);
        let mut list=before[&key(201)].data().to_vec();put64(&mut list,9+i as usize*73,6*SOL+STAKE_RENT-native);bytes(&mut expected,key(201),list);
        let mut header=before[&target(1)].data().to_vec();for(j,delta)in[(0,q),(2,q),(3,native),(4,native),(11,1),(12,1)]{round_cumulative(&mut header,j,prior.cumulative[j]+delta);}bytes(&mut expected,target(1),header);
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    }
    let assigned=snapshot(&bank,"all-legs-assigned");assert_eq!(round(&assigned).cumulative[0],target_q);assert_eq!(round(&assigned).cumulative[12],2);
    let rewarded=external_cooldown_reward(&bank);
    rollback(&bank,"active-finalization",vec![finalize(0)],&mut nonce,None);
    // Advance real Bank epochs/history. No PIV/external economic account writes.
    let operations_before=assigned[&target(11)].lamports();let mut finalized=0;
    // Independent fixed-point9% recurrence with rewarded delegation gives
    // epoch13 [75_547_234,54_524_390], epoch14 [0,0]. Actual Stake decides readiness.
    // Bind the finite bound to this fixture's actual assigned delegation totals.
    assert_eq!([u64at(rewarded[&stake(0)].data(),156),u64at(assigned[&stake(1)].data(),156)],[5_000_010_000,3_608_636_361]);
    assert_eq!(u64at(assigned[&source(0)].data(),156)+u64at(assigned[&source(1)].data(),156),3_391_363_639);
    for i in 0..2{assert_eq!(u64at(assigned[&stake(i)].data(),164),u64::MAX);assert_eq!(u64at(assigned[&stake(i)].data(),172),0);}
    for epoch in 1..=FINALIZATION_EPOCH_BOUND{
        let slot=bank.epoch_schedule().get_first_slot_in_epoch(epoch);
        // Construct before taking the fork write lock: Bank construction itself
        // may consult the program cache and its fork graph.
        let warped=Bank::warp_from_parent(bank,leader,slot);
        let warped=forks.write().unwrap().insert(warped).clone_without_scheduler();
        assert_runtime_capabilities(&warped,"epoch-warp",&capability_accounts);
        assert_registered_cache(&warped,"epoch-warp");
        bank=Bank::new_from_parent_with_bank_forks(&forks,warped,leader,slot+1);assert_eq!(bank.epoch(),epoch);
        assert_runtime_capabilities(&bank,"epoch-child",&capability_accounts);
        assert_registered_cache(&bank,"epoch-child");
        let(before,after)=success(&bank,&format!("epoch-{epoch}-pool-update"),vec![update_validators(),update_pool()],&mut nonce);
        let mut expected=before.clone();let mut pool=before[&JITO_POOL].data().to_vec();let(t,s,_)=pool_ratio(&before[&JITO_POOL]);put64(&mut pool,274,epoch);put64(&mut pool,419,s);put64(&mut pool,427,t);bytes(&mut expected,JITO_POOL,pool);
        let mut list=before[&key(201)].data().to_vec();for i in 0..2{put64(&mut list,25+i*73,epoch);}bytes(&mut expected,key(201),list);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        if finalized==0{
            let before=snapshot(&bank,&format!("epoch-{epoch}-finalization-before"));let t=tx(&bank,vec![finalize(1)],nonce);nonce+=1;let c=execute(&bank,&format!("epoch-{epoch}-finalize-second"),&t).unwrap();let after=snapshot(&bank,&format!("epoch-{epoch}-finalization-after"));
            if c.status.is_err(){inactive_failure(&c,&t);let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);continue;}
            assert_finalization(&before,&after,1);assert_eq!(round(&after).cumulative[13],1);
        }
        rollback(&bank,"reward-finalization-late-failure",vec![finalize(0),failed_outer()],&mut nonce,Some(STAKE));
        let(before,after)=success(&bank,"finalize-first",vec![finalize(0)],&mut nonce);assert_eq!(round(&after).cumulative[13],2);
        assert_eq!(round(&after).state,2);assert_reward_finalization(&before,&after);
        finalized=2;break;
    }
    assert_eq!(finalized,2,"bounded real deactivation progression must complete");
    // Preserved G correctly required recovery: projected protected value was one
    // lamport below the settled HWM. This fresh success fixture adds an explicit
    // external economic stimulus, never resetting or bypassing that recovery.
    // At this exact ratio, 3 reserve lamports are the minimum needed to increase
    // the held principal token floor by 1; frozen distribution amounts stay fixed.
    let(before,after)=success(&bank,"external-reserve-appreciation",vec![solana_system_interface::instruction::transfer(&key(220),&key(202),3),update_pool()],&mut nonce);
    let mut expected=before.clone();debit(&mut expected,key(220),3);credit(&mut expected,key(202),3);
    let(t,s,_)=pool_ratio(&before[&JITO_POOL]);let q=units(&before[&target(14)]);let prior_value=value(q,t,s);
    assert_eq!((q,t,s),(111_108_750_001,1_191_391_363_639,1_092_108_750_001));
    assert_eq!(value(q,t+2,s),prior_value);assert_eq!(value(q,t+3,s),prior_value+1);
    let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t+3);bytes(&mut expected,JITO_POOL,pool);
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    assert_eq!(after[&target(1)],before[&target(1)],"frozen round remains unchanged");
    assert_eq!(value(units(&after[&target(14)]),pool_ratio(&after[&JITO_POOL]).0,s),121_209_545_456);
    let before_settle=snapshot(&bank,"before-settlement");let r=round(&before_settle);assert_eq!(r.cumulative[9],10_000);assert_eq!(r.cumulative[10],0);
    let metadata_rents=assigned[&leg(0)].lamports()+assigned[&leg(1)].lamports();
    assert_eq!(r.cumulative[7],2*STAKE_RENT);assert_eq!(r.cumulative[8],metadata_rents);
    assert_eq!(before_settle[&target(11)].lamports(),operations_before+2*STAKE_RENT+metadata_rents);
    let eligible=r.snapshot[20]+r.cumulative[5];let net=eligible.min(outgoing);let paid_h=value(net,5900,8050).min(htfp);let paid_t=value(net,1950,8050).min(team);let paid_k=value(net,200,8050).min(kif);let paid=paid_h+paid_t+paid_k;let dust=net-paid;let conservative=eligible-net;
    rollback(&bank,"settlement-late-failure",vec![settle(&w),failed_outer()],&mut nonce,Some(PROGRAM));
    let(before,after)=success(&bank,"settlement",vec![settle(&w)],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(12),paid);credit(&mut expected,w.recipients[0],paid_h);credit(&mut expected,w.recipients[1],paid_t);credit(&mut expected,target(13),paid_k);
    let mut c=config(&before);let hwm_delta=compound+splitdust+r.snapshot[21]+dust+conservative;c.n[1]+=hwm_delta;c.n[10]+=gross;c.n[11]+=paid_h;c.n[12]+=paid_t;c.n[13]+=paid_k;c.n[7]+=paid_k;c.n[15]+=compound;c.n[16]+=splitdust+r.snapshot[21]+dust+conservative;
    c.n[6]=10_000;c.n[18]+=10_000;write_config(&mut expected,c.clone());let mut reward=before[&target(3)].data().to_vec();put64(&mut reward,60,paid_k);put64(&mut reward,68,paid_k);bytes(&mut expected,target(3),reward);
    let mut header=before[&target(1)].data().to_vec();header[11]=3;header[13]=1;round_cumulative(&mut header,15,0);
    for(j,n)in [r.settlement[0],r.settlement[1],net,paid_h,paid_t,paid_k,dust,paid,r.cumulative[14]-paid,conservative,paid_k,0,0,hwm_delta,c.n[1]].into_iter().enumerate(){round_settlement(&mut header,j,n);}bytes(&mut expected,target(1),header);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let settled=round(&after);assert_eq!(settled.state,3);assert_eq!(&settled.settlement[2..8],&[net,paid_h,paid_t,paid_k,dust,paid]);assert_eq!(settled.settlement[14],c.n[1]);
    rollback(&bank,"integration-late-failure",vec![integrate(),failed_outer()],&mut nonce,Some(TOKEN));
    let(before,after)=success(&bank,"pending-integration",vec![integrate()],&mut nonce);let mut expected=before.clone();let floor=g.rent.minimum_balance(0);let physical=before[&target(9)].lamports()-floor;let escrow=before[&target(12)].lamports()-floor;
    assert_eq!(physical,SOL/5);debit(&mut expected,target(9),physical);debit(&mut expected,target(12),escrow);credit(&mut expected,target(10),physical+escrow);token_delta(&mut expected,target(15),-(SOL as i64/2));token_delta(&mut expected,target(14),SOL as i64/2);
    let mut c=config(&before);let(t,s,_)=pool_ratio(&before[&JITO_POOL]);let contribution=c.n[5]+value(c.n[4],t,s);c.n[1]+=contribution;c.n[2]=units(&expected[&target(14)]);c.n[3]=expected[&target(10)].lamports()-floor-c.n[6];c.n[4]=0;c.n[5]=0;c.n[9]+=contribution;assert!(c.n[3]+value(c.n[2],t,s)>=c.n[1]);write_config(&mut expected,c.clone());
    let mut idle=w.state_bytes()[1].clone();idle[22]=1;let summary=[0,bank.clock().unix_timestamp as u64,gross,paid,contribution,c.n[1],target_q,2,10_000,paid_k,0];for(i,n)in summary.into_iter().enumerate(){put64(&mut idle,23+i*8,n);}bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);

    assert_eq!(bank.epoch(),14);let c=config(&after);let(t,s,_)=pool_ratio(&after[&JITO_POOL]);
    assert_eq!((c.n[1],c.n[3],c.n[6],c.n[18]),(121_955_000_003,200_000_002,10_000,10_000));
    assert_eq!(c.n[3]+value(c.n[2],t,s),c.n[1]);assert_eq!(after[&target(10)].lamports()-floor,200_010_002);
    emit(json!({"kind":"cooldown_reward_retained","next_yield":10_000,"cumulative_reward":10_000,"historical_value":121_955_000_003_u64,
        "hwm":121_955_000_003_u64,"historical_sol":200_000_002,"principal_sol":200_010_002,"paid_htfp":paid_h,"paid_team":paid_t,"paid_kif":paid_k,"full_account_oracle":true}));
    cycle_clock(&bank,"reward-next-cycle-time",2_592_000);assert_eq!(u64at(&c.tail,0),0);
    cycle_activity(&bank,&w,0,1,"reward-next-heartbeat",&mut nonce);
    rollback(&bank,"reward-next-prepare-late-failure",vec![cycle_prepare(),failed_outer()],&mut nonce,Some(PROGRAM));
    let(before,after)=success(&bank,"reward-next-prepare",vec![cycle_prepare()],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(10),8050);credit(&mut expected,target(12),8050);let mut c=config(&before);c.prepared=Some(2_592_000);c.n[0]=2;c.n[6]=0;
    write_config(&mut expected,c);bytes(&mut expected,target(1),reward_next_header(&w,&before,&bank));
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    emit(json!({"kind":"cooldown_reward_later_split","gross":10_000,"historical_surplus":0,"prior_next_yield":10_000,"prior_yield_used":8050,
        "htfp":5900,"compound":1950,"team":1950,"kif":200,"dust":0,"active_count":1,"period":1,"new_legs":0,"full_account_oracle":true}));
    let(before,after)=success(&bank,"reward-next-settlement",vec![settle(&w)],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(12),8050);credit(&mut expected,w.recipients[0],5900);credit(&mut expected,w.recipients[1],1950);credit(&mut expected,target(13),200);
    let mut c=config(&before);c.n[1]+=1950;c.n[7]+=200;c.n[10]+=10_000;c.n[11]+=5900;c.n[12]+=1950;c.n[13]+=200;c.n[15]+=1950;
    write_config(&mut expected,c.clone());let mut reward=before[&target(3)].data().to_vec();put64(&mut reward,60,paid_k+200);put64(&mut reward,68,paid_k+200);bytes(&mut expected,target(3),reward);
    let mut header=before[&target(1)].data().to_vec();header[11]=3;header[13]=1;put64(&mut header,241+88+15*8,0);
    for(j,n)in [1950,121_955_001_953,8050,5900,1950,200,0,8050,0,0,200,0,0,1950,121_955_001_953].into_iter().enumerate(){put64(&mut header,683+88+j*8,n);}
    bytes(&mut expected,target(1),header);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"reward-next-integration",vec![integrate()],&mut nonce);let mut expected=before.clone();
    let mut c=config(&before);c.n[3]+=1950;write_config(&mut expected,c);
    let mut idle=w.state_bytes()[1].clone();idle[22]=1;for(i,n)in [1,2_592_000,10_000,8050,0,121_955_001_953,0,0,0,200,0].into_iter().enumerate(){put64(&mut idle,23+i*8,n);}
    bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let c=config(&after);assert_eq!((c.n[1],c.n[3],c.n[6],c.n[18]),(121_955_001_953,200_001_952,0,10_000));
    assert_eq!(c.n[3]+value(c.n[2],t,s),c.n[1]);assert_eq!(round(&after).state,0);
    assert_eq!((c.n[4],c.n[5],c.n[7],c.n[8]),(0,0,216_363_836,0));
    assert_runtime_capabilities(&bank,"reward-final",&capability_accounts);assert_registered_cache(&bank,"reward-final");
    emit(json!({"kind":"cooldown_reward_complete","status":"PASS","transactions":nonce,"completed_rounds":2,"epoch":14,"legs":2,
        "synthetic_reward":10_000,"inflation_executed":false,"first_hwm":121_955_000_003_u64,"final_hwm":121_955_001_953_u64,
        "later_gross":10_000,"later_htfp":5900,"later_compound":1950,"later_team":1950,"later_kif":200,
        "next_yield":0,"cumulative_reward":10_000,"pending_sol":0,"pending_tokens":0,"kif_liability":216_363_836,"kif_carry":0,
        "recovered_stake_rent":4_565_760,"recovered_metadata_rent":5_442_720,"final_state":0,"synthetic_clock":true,
        "live_ready":false,"signature_verified":false,"actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","Stake5.1.0"]}));
}

// A-004 later compounding profile: the complete earlier source remains unchanged.
// Copy S's bounded economic sequence to retain its exact transaction/map prefix.
fn compound_deposit(amount:u64,minimum:u64)->Instruction{
    let mut accounts=base(&[0,3,7,10,14,16,17,18]);accounts.push(meta(withdraw(),false,false));
    let mut args=amount.to_le_bytes().to_vec();args.extend(minimum.to_le_bytes());piv(b"PIV1SP01",&args,accounts)
}
fn compound_reject(bank:&Bank,name:&str,amount:u64,minimum:u64,code:u32,nonce:&mut u32){
    let before=snapshot(bank,&format!("{name}-before"));let t=tx(bank,vec![compound_deposit(amount,minimum)],*nonce);*nonce+=1;
    let c=execute(bank,name,&t).unwrap();assert_eq!(c.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(code))));
    assert!(c.inner_instructions.as_ref().unwrap().iter().all(|inner|inner.is_empty()));
    assert!(!c.log_messages.as_ref().unwrap().iter().any(|line|line.starts_with("Program data: ")));
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);
    assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));
    assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);
    emit(json!({"kind":"compound_rejection","case":name,"amount":amount,"minimum":minimum,"error":code,
        "no_cpi":true,"no_events":true,"fee_only":true,"identical_replay_no_fee":true}));
}
fn compound_attempt(bank:&Bank,name:&str,late_outer:bool,nonce:&mut u32)->Accounts{
    let before=snapshot(bank,&format!("{name}-before"));let mut ixs=vec![compound_deposit(2_458_999_998,1_891_538_460)];
    if late_outer{ixs.push(failed_outer());}let t=tx(bank,ixs,*nonce);*nonce+=1;let c=execute(bank,name,&t).unwrap();
    assert_eq!(c.status,if late_outer{Err(TransactionError::InstructionError(3,InstructionError::InvalidInstructionData))}else{Ok(())});
    let logs=c.log_messages.as_ref().unwrap();assert!(logs.contains(&format!("Program {PROGRAM} success")));
    let mut event=Sha256::digest(b"event:PendingSolStaked")[..8].to_vec();event.extend(target(0).as_ref());
    for n in [2_458_999_998,1_891_538_460,27_159_000_000,27_159_000_000]{append(&mut event,n);}assert_eq!(event.len(),72);
    let events=logs.iter().filter(|line|line.starts_with("Program data: ")).collect::<Vec<_>>();
    assert_eq!(events.len(),1);assert_eq!(events[0],&format!("Program data: {}",insuff_base64(&event)));
    let calls=c.inner_instructions.as_ref().unwrap().iter().flatten().filter(|call|
        t.message.account_keys[call.instruction.program_id_index as usize]==JITO_PROGRAM).collect::<Vec<_>>();
    assert_eq!(calls.len(),1);let ix=&calls[0].instruction;let mut data=vec![25];append(&mut data,2_458_999_998);append(&mut data,1_891_538_460);assert_eq!(ix.data,data);
    let accounts=ix.accounts.iter().map(|i|t.message.account_keys[*i as usize]).collect::<Vec<_>>();
    assert_eq!(accounts,vec![JITO_POOL,withdraw(),key(202),target(10),target(14),key(203),key(204),JITO_MINT,system_program::id(),TOKEN]);
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before.clone();
    if !late_outer{
        debit(&mut expected,target(10),2_458_999_998);credit(&mut expected,key(202),2_458_999_998);token_delta(&mut expected,target(14),1_891_538_460);
        let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,1_302_458_999_998);put64(&mut pool,266,1_001_891_538_460);bytes(&mut expected,JITO_POOL,pool);
        let mut mint=before[&JITO_MINT].data().to_vec();put64(&mut mint,36,1_001_891_538_460);bytes(&mut expected,JITO_MINT,mint);
        let mut next=config(&before);next.n[2]=20_891_538_460;next.n[3]=2;write_config(&mut expected,next);
    }
    debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);
    assert_eq!(after[&target(1)],before[&target(1)],"entire completed summary and header unchanged");
    if late_outer{
        assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));
        assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);
    }
    emit(json!({"kind":"compound_attempt","case":name,"late_outer":late_outer,"committed":!late_outer,
        "event_data_hex":hex(&event),"event_verified":true,"protected_cpi_verified":true,"full_account_oracle":true,
        "prior_summary_unchanged":true,"identical_replay_no_fee":late_outer}));after
}
#[test]
fn post_cycle_compounding_production_lifecycle(){
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);
    assert!(path.is_absolute());assert_eq!(path.parent().unwrap().canonicalize().unwrap(),path.parent().unwrap());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(w,extras)=external_world();let g=genesis(&w,extras);let leader=SlotLeader{id:key(246),vote_address:key(247)};
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    let mut capability_accounts=Accounts::new();for feature in REQUIRED_FEATURES{capability_accounts.insert(feature,AccountSharedData::from(g.accounts[&feature].clone()));}
    for k in [STAKE,program_data(STAKE)]{capability_accounts.insert(k,AccountSharedData::from(g.accounts[&k].clone()));}
    assert_runtime_capabilities(&bank,"cycles-initial",&capability_accounts);
    emit(json!({"kind":"fixture","profile":"post-cycle-compounding","genesis_hash":g.hash().to_string(),"synthetic_external_pool":true,"synthetic_governance":true,
        "synthetic_clock":true,"heap_bytes":HEAP,"unsigned":true,"economic_piv_seeded":false}));
    let initial=snapshot(&bank,"cycles-initial");for i in 0..16{assert!(!initial.contains_key(&target(i)));}
    let(before,after)=success(&bank,"cycles-initialize",vec![w.outer.clone()],&mut nonce);let mut expected=before.clone();let states=w.state_bytes();
    for i in 0..16{let d=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};expected.insert(target(i),account(World::target_owner(i),w.target_balance(i),d));}
    debit(&mut expected,w.roles[w.payer].key,w.shortfall());expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    assert_eq!(u64at(&config(&after).tail,0),0,"fixed KIF anchor");
    let(before,after)=success(&bank,"cycles-intake",vec![deposit_sol(SOL),deposit_token(19*SOL)],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,key(220),SOL);credit(&mut expected,target(9),SOL);token_delta(&mut expected,key(221),-(19*SOL as i64));token_delta(&mut expected,target(15),19*SOL as i64);
    let mut c=config(&before);c.n[4]=19*SOL;c.n[5]=SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"cycles-bootstrap",vec![bootstrap()],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(9),SOL);credit(&mut expected,target(10),SOL);token_delta(&mut expected,target(15),-(19*SOL as i64));token_delta(&mut expected,target(14),19*SOL as i64);
    let mut c=config(&before);c.n[1]=20*SOL;c.n[2]=19*SOL;c.n[3]=SOL;c.n[4]=0;c.n[5]=0;c.n[9]=20*SOL;
    write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let floor=g.rent.minimum_balance(0);let mut final_accounts=after;
    for cycle in 0..3_u64{
        let prefix=format!("cycle-{cycle}");let timestamp=[1_728_000,2_592_000,5_184_000][cycle as usize];
        let(before,after)=success(&bank,&format!("{prefix}-yield-and-pending"),vec![solana_system_interface::instruction::transfer(&key(220),&key(202),100*SOL),update_pool(),deposit_sol(2*SOL)],&mut nonce);
        let mut expected=before.clone();debit(&mut expected,key(220),102*SOL);credit(&mut expected,key(202),100*SOL);credit(&mut expected,target(9),2*SOL);
        let(t,s,e)=pool_ratio(&before[&JITO_POOL]);assert_eq!((s,e),(1000*SOL,0));let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t+100*SOL);bytes(&mut expected,JITO_POOL,pool);
        let mut c=config(&before);c.n[5]+=2*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        if cycle==1{
            cycle_clock(&bank,"cycle-cadence-clock-before",timestamp-1);
            cycle_reject(&bank,"cycle-cadence-before",cycle_prepare(),6038,&mut nonce);
        }
        cycle_clock(&bank,&format!("{prefix}-time"),timestamp);
        if cycle==2{for index in 0..3{cycle_activity(&bank,&w,index,2,&format!("{prefix}-heartbeat-{index}"),&mut nonce);}}
        if cycle==0{rollback(&bank,"cycle-prepare-late-failure",vec![cycle_prepare(),failed_outer()],&mut nonce,Some(PROGRAM));}
        let(before,after)=success(&bank,&format!("{prefix}-prepare"),vec![cycle_prepare()],&mut nonce);let mut expected=before.clone();
        debit(&mut expected,target(9),1_529_500_000);credit(&mut expected,target(12),1_529_500_000);
        let mut c=config(&before);c.prepared=Some(timestamp as u64);c.n[0]+=1;write_config(&mut expected,c);
        bytes(&mut expected,target(1),cycle_header(&w,&before,timestamp as u64,bank.slot(),0,cycle,if cycle==2{7}else{0},if cycle==2{3}else{0}));
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);assert_eq!(round(&after).seq,cycle);
        if cycle==0{
            cycle_reject(&bank,"cycle-already-active",cycle_prepare(),6034,&mut nonce);
            // Activity after the frozen zero-active snapshot cannot earn retroactively.
            cycle_activity(&bank,&w,0,0,"cycle-late-heartbeat",&mut nonce);
            assert_cycle_cache(&bank,"cycles-after-first-heartbeat");
            cycle_clock(&bank,"cycle-delayed-settlement",timestamp+86_400);
        }
        if cycle==2{cycle_activity(&bank,&w,3,2,"cycle-active-late-heartbeat",&mut nonce);}
        if cycle==1{rollback(&bank,"cycle-settlement-late-failure",vec![settle(&w),failed_outer()],&mut nonce,Some(PROGRAM));}
        let(before,after)=success(&bank,&format!("{prefix}-settle"),vec![settle(&w)],&mut nonce);let mut expected=before.clone();
        let zero=[19_000_000,28_500_000,0][cycle as usize];let carry=[19_000_000,28_500_000,2][cycle as usize];let liability=if cycle==2{66_499_998}else{0};
        debit(&mut expected,target(12),1_529_500_000);credit(&mut expected,w.recipients[0],1_121_000_000);credit(&mut expected,w.recipients[1],370_500_000);
        credit(&mut expected,target(13),38_000_000);debit(&mut expected,target(13),zero);credit(&mut expected,target(10),zero);
        let mut c=config(&before);c.n[1]+=370_500_000+zero;c.n[7]+=liability;c.n[8]=carry;c.n[10]+=1_900_000_000;c.n[11]+=1_121_000_000;c.n[12]+=370_500_000;c.n[13]+=liability;c.n[15]+=370_500_000;c.n[17]+=zero;
        write_config(&mut expected,c);bytes(&mut expected,target(1),cycle_settlement_bytes(&before,zero,carry,liability));
        if cycle==2{for index in 0..3{let k=target(3+index);let mut b=before[&k].data().to_vec();put64(&mut b,60,22_166_666);put64(&mut b,68,22_166_666);bytes(&mut expected,k,b);}}
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        assert_eq!(config(&after).prepared,Some(timestamp as u64),"settlement never restarts cadence");
        if cycle==2{rollback(&bank,"cycle-integration-late-failure",vec![integrate(),failed_outer()],&mut nonce,Some(PROGRAM));}
        let(before,after)=success(&bank,&format!("{prefix}-integrate"),vec![integrate()],&mut nonce);let mut expected=before.clone();
        assert_eq!(before[&target(9)].lamports()-floor,470_500_000);assert_eq!(before[&target(12)].lamports(),floor);
        debit(&mut expected,target(9),470_500_000);credit(&mut expected,target(10),470_500_000);
        let mut c=config(&before);c.n[1]+=2*SOL;c.n[3]=expected[&target(10)].lamports()-floor;c.n[5]=0;c.n[9]+=2*SOL;write_config(&mut expected,c.clone());
        let mut idle=w.state_bytes()[1].clone();idle[22]=1;
        for(i,n)in [cycle,bank.clock().unix_timestamp as u64,1_900_000_000,1_529_500_000,2*SOL,c.n[1],0,0,0,liability,carry].into_iter().enumerate(){put64(&mut idle,23+i*8,n);}
        bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        assert_eq!(c.n[1],[22_389_500_000,24_788_500_000,27_159_000_000][cycle as usize]);
        assert_eq!(c.n[3]+value(c.n[2],(1100+100*cycle)*SOL,1000*SOL),c.n[1]);
        assert_eq!(after[&target(13)].lamports()-floor,c.n[7]+c.n[8]);
        for index in 0..6{assert_eq!(u64at(after[&target(3+index)].data(),60),if cycle==2&&index<3{22_166_666}else{0});}
        emit(json!({"kind":"cycle_complete","sequence":cycle,"period":cycle,"prepared_at":timestamp,"completed_at":bank.clock().unix_timestamp,
            "active_count":if cycle==2{3}else{0},"gross":1_900_000_000,"kif_current":38_000_000,"kif_carry_input":([0,19_000_000,28_500_000][cycle as usize]),
            "kif_zero_compound":zero,"kif_carry_next":carry,"new_liability":liability,"hwm":c.n[1],"pending_sol":c.n[5],"pending_tokens":c.n[4],"full_account_oracle":true}));
        final_accounts=after;
    }
    let c=config(&final_accounts);assert_eq!(c.n,[3,27_159_000_000,19*SOL,2_459_000_000,0,0,0,66_499_998,2,26*SOL,5_700_000_000,3_363_000_000,1_111_500_000,66_499_998,0,1_111_500_000,0,47_500_000,0]);
    assert_eq!(c.prepared,Some(5_184_000));assert_eq!(c.insufficient,None);assert_eq!(round(&final_accounts).state,0);
    assert_eq!(final_accounts[&target(11)],account(system_program::id(),floor,vec![]));
    assert_runtime_capabilities(&bank,"cycles-final",&capability_accounts);assert_cycle_cache(&bank,"cycles-final");
    // Bind the actual completed terminal state before any later conversion.
    assert_eq!(pool_ratio(&final_accounts[&JITO_POOL]),(1_300_000_000_000,1_000_000_000_000,0));
    assert_eq!(u64at(final_accounts[&JITO_MINT].data(),36),1_000_000_000_000);
    assert_eq!(units(&final_accounts[&target(14)]),19_000_000_000);
    assert_eq!(final_accounts[&target(10)].lamports()-floor,2_459_000_000);
    let prior_summary=final_accounts[&target(1)].clone();assert_eq!(prior_summary.data()[22],1);assert_eq!(u64at(prior_summary.data(),23),2);
    assert_eq!(value(2_458_999_998,1_000_000_000_000,1_300_000_000_000),1_891_538_460);
    assert_eq!(value(20_891_538_460,1_302_458_999_998,1_001_891_538_460)+2,27_159_000_000);
    emit(json!({"kind":"compound_ready","completed_rounds":3,"prior_sequence":2,"next_sequence":3,
        "pool_total":1_300_000_000_000_u64,"pool_supply":1_000_000_000_000_u64,"historical_sol":2_459_000_000_u64,
        "historical_tokens":19_000_000_000_u64,"hwm":27_159_000_000_u64,"kif_liability":66_499_998,"kif_carry":2,"full_account_oracle":true}));
    compound_reject(&bank,"compound-minimum-reject",2_458_999_998,1_891_538_461,6032,&mut nonce);
    compound_reject(&bank,"compound-queue-reject",2_459_000_001,0,6028,&mut nonce);
    compound_attempt(&bank,"compound-late-failure",true,&mut nonce);
    let after=compound_attempt(&bank,"compound-success",false,&mut nonce);let c=config(&after);
    assert_eq!(c.n,[3,27_159_000_000,20_891_538_460,2,0,0,0,66_499_998,2,26*SOL,5_700_000_000,3_363_000_000,1_111_500_000,66_499_998,0,1_111_500_000,0,47_500_000,0]);
    assert_eq!(c.prepared,Some(5_184_000));assert_eq!(c.insufficient,None);assert_eq!(after[&target(1)],prior_summary);
    assert_eq!(after[&target(10)].lamports(),floor+2);assert_eq!(after[&target(13)].lamports(),floor+66_500_000);
    assert_eq!(c.n[3]+value(c.n[2],1_302_458_999_998,1_001_891_538_460),c.n[1]);
    assert_runtime_capabilities(&bank,"compound-final",&capability_accounts);assert_cycle_cache(&bank,"compound-final");
    emit(json!({"kind":"post_cycle_compounding_complete","status":"PASS","transactions":nonce,"completed_rounds":3,
        "prior_sequence":2,"next_sequence":3,"deposited_sol":2_458_999_998_u64,"minted_tokens":1_891_538_460,
        "historical_sol":c.n[3],"historical_tokens":c.n[2],"final_hwm":c.n[1],"historical_value":27_159_000_000_u64,
        "pool_total":1_302_458_999_998_u64,"pool_supply":1_001_891_538_460_u64,"kif_liability":c.n[7],"kif_carry":c.n[8],
        "pending_sol":0,"pending_tokens":0,"next_yield":0,"prior_summary_unchanged":true,"rent_unchanged":true,
        "final_state":0,"synthetic_clock":true,"real_walltime":false,"live_ready":false,"signature_verified":false,"stake_executed":false,
        "actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","synthetic-caller"],
        "loaded_programs":["PIV1","synthetic-caller","Token8.0.0","SPLpool2.0.3","Stake5.1.0"]}));
}

// P-023 positive withdrawal fee profile. Earlier Rust bytes remain unchanged.
// Fee fields are external genesis facts; all PIV transitions execute their ELF.
fn fee_prepared_bytes(w:&World,time:u64,slot:u64,epoch:u64,gross:u64,target_q:u64)->Vec<u8>{
    let debit=value(119*SOL,1200*SOL,1100*SOL)-value(119*SOL-target_q,1200*SOL,1100*SOL);
    let mut b=prepared_bytes_with_book_debit(w,time,slot,epoch,gross,target_q,debit);
    for(i,n)in[(9,1),(10,1000),(23,917_584_252),(24,8),(25,8_599_167_707)]{put64(&mut b,23+i*8,n);}b
}
fn fee_leg_bytes(i:u64,epoch:u64,total:u64,supply:u64,q:u64,fee:u64,native:u64)->Vec<u8>{
    let mut b=leg_bytes(i,epoch,total,supply,q,native,917_584_252);
    for(j,n)in[(3,1),(4,1000),(5,917_584_252),(7,fee),(8,q-fee)]{put64(&mut b,102+j*8,n);}b
}

#[test]
fn delayed_withdrawal_prefers_funded_source_and_uses_exact_position_debit() {
    delayed_withdrawal_correction_fixture(2, 2);
}

#[test]
fn delayed_withdrawal_initiates_with_dated_testnet_list_geometry() {
    delayed_withdrawal_correction_fixture(10_000, 848);
}

fn delayed_withdrawal_correction_fixture(allocated_records: usize, records: usize) {
    const HELD: u64 = 10_000_000_000;
    const OLD_HWM: u64 = 13_136_645_959;
    const TOTAL: u64 = 15_000_000_000;
    let selected_index = records - 2;
    let with_selected_index = |mut instruction: Instruction| {
        let argument = instruction.data.get_mut(9..).unwrap();
        argument.copy_from_slice(&u32::try_from(selected_index).unwrap().to_le_bytes());
        instruction
    };
    let (mut world, mut extras) = external_world();
    let preferred = key(211);
    let pool = world.roles.iter_mut().find(|role| role.key == JITO_POOL).unwrap();
    put64(&mut pool.data, 258, TOTAL);
    put64(&mut pool.data, 266, HELD);
    assert_eq!(pool.data[348], 0);
    pool.data[348] = 1;
    pool.data.splice(349..349, preferred.to_bytes());
    put64(&mut pool.data, 397, 1000);
    put64(&mut pool.data, 405, 1);
    pool.lamports = (128 + pool.data.len() as u64) * 6960;
    let mint = world.roles.iter_mut().find(|role| role.key == JITO_MINT).unwrap();
    put64(&mut mint.data, 36, HELD);
    let fee_receiver = world.roles.iter_mut().find(|role| role.key == key(203)).unwrap();
    put64(&mut fee_receiver.data, 64, 0);
    let external_tokens = extras.iter_mut().find(|(address, _)| *address == key(221)).unwrap();
    external_tokens.1.set_data_from_slice(&token(key(220), 0));

    let limit = STAKE_RENT + SOL + 2;
    let preferred_account = extras.iter_mut().find(|(address, _)| *address == source(1)).unwrap();
    preferred_account.1.set_lamports(limit + 1);
    preferred_account.1.set_data_from_slice(&stake_state(Some(preferred), SOL + 3));
    let reserve = world.roles.iter_mut().find(|role| role.key == key(202)).unwrap();
    reserve.lamports = TOTAL - (6*SOL + STAKE_RENT) - (limit + 1);
    let list = world.roles.iter_mut().find(|role| role.key == key(201)).unwrap();
    let selected_entry = list.data[9..82].to_vec();
    let mut preferred_entry = list.data[82..155].to_vec();
    put64(&mut preferred_entry, 0, limit + 1);
    list.data.resize(9 + 73*allocated_records, 0);
    list.data[1..5].copy_from_slice(&(allocated_records as u32).to_le_bytes());
    list.data[5..9].copy_from_slice(&(records as u32).to_le_bytes());
    // Two sources have stake. The other populated rows have zero balances.
    // Place both real sources late to exercise SPL's active and vote scans.
    for (index, record) in list.data[9..].chunks_exact_mut(73).take(selected_index).enumerate() {
        record.fill(0);
        record[41..49].copy_from_slice(&((index + 1) as u64).to_le_bytes());
    }
    let selected_offset = 9 + 73 * selected_index;
    list.data[selected_offset..selected_offset+73].copy_from_slice(&selected_entry);
    let last = 9 + 73*(records-1);
    list.data[last..last+73].copy_from_slice(&preferred_entry);
    if records < allocated_records {
        *list.data.last_mut().unwrap() = 0xa5;
    }
    list.lamports = (128 + list.data.len() as u64) * 6960;

    let mut g = genesis(&world, extras);
    let initialized = world.state_bytes();
    for i in 0..16 {
        let mut data = if i < 9 { initialized[i].clone() }
            else if i < 14 { vec![] } else { world.token_bytes() };
        if i == 1 {
            data[8] = 3;
            data.resize(1199, 0);
        }
        let mut balance = g.rent.minimum_balance(data.len());
        if i == 11 { balance += 25_000_000; }
        g.accounts.insert(target(i), account(World::target_owner(i), balance, data).into());
    }
    let old_config = AccountSharedData::from(g.accounts[&target(0)].clone());
    let mut opening = Config::read(&old_config);
    opening.n[1] = OLD_HWM;
    opening.n[2] = HELD;
    opening.n[9] = OLD_HWM;
    g.accounts.insert(target(0), account(PROGRAM, old_config.lamports(), opening.bytes()).into());
    g.accounts.insert(target(14), account(TOKEN, g.rent.minimum_balance(165), token(authority(), HELD)).into());

    let path = Path::new(&env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap())
        .join(format!("preferred-exact-debit-{allocated_records}-{records}"));
    fs::create_dir(&path).unwrap();
    let leader = SlotLeader { id: key(246), vote_address: key(247) };
    let root = Bank::new_with_paths_for_tests(&g, Some(bounded()), vec![path], Some(leader));
    let (root, forks) = root.wrap_with_bank_forks_for_tests();
    let bank = Bank::new_from_parent_with_bank_forks(&forks, root, leader, 1);
    let mut clock = bank.clock();
    clock.unix_timestamp = 1_000_000;
    bank.set_sysvar_for_tests(&clock);
    let config_before = bank.get_account(&target(0)).unwrap();
    let round_before = bank.get_account(&target(1)).unwrap();
    let rejected_tx = tx(&bank, vec![with_selected_index(prepare())], 0);
    let refused = execute(&bank, "preferred-above-threshold", &rejected_tx).unwrap();
    assert_eq!(refused.status, Err(TransactionError::InstructionError(2, InstructionError::Custom(6046))));
    assert_eq!(bank.get_account(&target(0)).unwrap(), config_before);
    assert_eq!(bank.get_account(&target(1)).unwrap(), round_before);

    // Advance the external fixture across the exact pinned threshold boundary.
    let mut list = bank.get_account(&key(201)).unwrap();
    let mut list_data = list.data().to_vec();
    put64(&mut list_data, last, limit);
    list.set_data_from_slice(&list_data);
    bank.store_account(&key(201), &list);
    let mut preferred_account = bank.get_account(&source(1)).unwrap();
    preferred_account.set_lamports(limit);
    preferred_account.set_data_from_slice(&stake_state(Some(preferred), SOL + 2));
    bank.store_account(&source(1), &preferred_account);
    let mut reserve = bank.get_account(&key(202)).unwrap();
    reserve.set_lamports(reserve.lamports() + 1);
    bank.store_account(&key(202), &reserve);

    let prepared = execute(&bank, "preferred-at-threshold", &tx(&bank, vec![with_selected_index(prepare())], 1)).unwrap();
    assert_eq!(prepared.status, Ok(()));
    let round = bank.get_account(&target(1)).unwrap();
    assert_eq!(&round.data()[8..12], &[3, round_before.data()[9], round_before.data()[10], 1]);
    let field = |index: usize| u64at(round.data(), 23 + index*8);
    assert_eq!(field(18), 1_500_000_001);
    assert_eq!(field(21), 1);
    assert_eq!(field(22), SOL);
    assert_eq!(field(26), 13_500_000_000);
    emit(json!({"kind":"preferred_exact_debit_preparation","allocated_records":allocated_records,
        "records":records,"preferred_row":records-1,"refusal_cu":refused.executed_units,
        "preparation_cu":prepared.executed_units,"new_target":SOL,"conversion_dust":1,
        "residual_hwm":13_500_000_000_u64,"local_unsigned_only":true}));

    let initiation_tx = tx(&bank, vec![with_selected_index(initiate(0))], 2);
    let initiated = execute(&bank, "preferred-fallback-actual-spl", &initiation_tx).unwrap();
    assert_eq!(initiated.status, Ok(()));
    let calls = &initiated.inner_instructions.as_ref().unwrap()[2];
    assert!(calls.iter().any(|call| initiation_tx.message.account_keys[call.instruction.program_id_index as usize] == JITO_PROGRAM
        && call.stack_height == 2));
    assert!(calls.iter().any(|call| initiation_tx.message.account_keys[call.instruction.program_id_index as usize] == STAKE
        && call.stack_height == 2 && call.instruction.data == 5_u32.to_le_bytes()));
    assert_eq!(units(&bank.get_account(&target(14)).unwrap()), HELD - SOL);
    assert_eq!(bank.get_account(&source(1)).unwrap(), preferred_account);
    put64(&mut list_data, selected_offset, 6*SOL + STAKE_RENT - 1_498_500_000);
    assert_eq!(bank.get_account(&key(201)).unwrap().data(), &list_data);
    let assigned = bank.get_account(&stake(0)).unwrap();
    assert_eq!(u64at(assigned.data(), 156), 1_498_500_000);
    assert_eq!(u64at(assigned.data(), 172), clock.epoch);
    assert_eq!(Config::read(&bank.get_account(&target(0)).unwrap()).n[1], OLD_HWM);
    emit(json!({"kind":"preferred_exact_debit_initiation","records":records,"allocated_bytes":list_data.len(),
        "selected_row":selected_index,"preferred_row":records-1,
        "initiation_cu":initiated.executed_units,"headroom_cu":u64::from(LIMIT-2)-initiated.executed_units,"input":SOL,
        "native_output":1_498_500_000,"hwm":OLD_HWM,"local_unsigned_only":true}));
}

#[test]
fn preferred_partition_pinned_bank() {
    let prototype = match env::var("PIV1_PARTITION_MODE").as_deref() {
        Ok("prototype") => true,
        Ok("installed") => false,
        _ => panic!("identify the PIV1 ELF as prototype or installed"),
    };
    for positive_fee in [false, true] {
        preferred_partition_case(prototype, positive_fee, 2);
    }
    if prototype {
        preferred_partition_case(true, false, 3);
    }
}

fn preferred_partition_case(prototype: bool, positive_fee: bool, capacity_delta: u64) {
    const SUPPLY: u64 = 1000 * SOL;
    const HELD: u64 = 20 * SOL;
    const RECORDS: usize = 848;
    const ALT_INDEX: usize = RECORDS - 2;
    const PREFERRED_INDEX: usize = RECORDS - 1;
    let total = SUPPLY - u64::from(positive_fee);
    let levy = |amount: u64| if positive_fee { amount.div_ceil(1000) } else { 0 };
    let redeem = |amount: u64| value(amount - levy(amount), total, SUPPLY);
    let minimum = (SOL..SOL + 2_000_000).find(|amount| redeem(*amount) >= SOL).unwrap();
    let fixed_target = 2 * minimum + 1;
    let gross = match positive_fee { false => 2_484_472_052, true => 2_486_959_016 };
    let outgoing = value(gross,5900,10000) + value(gross,1950,10000) + value(gross,200,10000);
    assert_eq!(outgoing, fixed_target);
    let opening_hwm = value(HELD,total,SUPPLY) - gross;
    let native_capacity = redeem(minimum + capacity_delta);
    assert!(redeem(minimum + capacity_delta + 1) > native_capacity);
    let preferred_open = STAKE_RENT + SOL + native_capacity;

    let (mut world,mut extras) = external_world();
    let pool = world.roles.iter_mut().find(|role| role.key == JITO_POOL).unwrap();
    put64(&mut pool.data,258,total);
    if positive_fee {
        put64(&mut pool.data,365,1000);
        put64(&mut pool.data,373,1);
    }
    let preferred_stake = extras.iter_mut().find(|(address,_)| *address == source(1)).unwrap();
    preferred_stake.1.set_lamports(preferred_open);
    preferred_stake.1.set_data_from_slice(&stake_state(Some(key(211)), SOL + native_capacity));
    let external_tokens = extras.iter_mut().find(|(address,_)| *address == key(221)).unwrap();
    external_tokens.1.set_data_from_slice(&token(key(220),0));
    let reserve = world.roles.iter_mut().find(|role| role.key == key(202)).unwrap();
    reserve.lamports += 6 * SOL + STAKE_RENT - preferred_open;
    reserve.lamports -= u64::from(positive_fee);
    let list = world.roles.iter_mut().find(|role| role.key == key(201)).unwrap();
    let alt_entry = list.data[9..82].to_vec();
    let mut preferred_entry = list.data[82..155].to_vec();
    put64(&mut preferred_entry,0,preferred_open);
    list.data.resize(730_009,0);
    list.data[1..5].copy_from_slice(&10_000_u32.to_le_bytes());
    list.data[5..9].copy_from_slice(&(RECORDS as u32).to_le_bytes());
    for (index,record) in list.data[9..].chunks_exact_mut(73).take(ALT_INDEX).enumerate() {
        record.fill(0);
        record[41..49].copy_from_slice(&((index+1) as u64).to_le_bytes());
    }
    let row = |index: usize| 9+73*index;
    list.data[row(ALT_INDEX)..row(PREFERRED_INDEX)].copy_from_slice(&alt_entry);
    list.data[row(PREFERRED_INDEX)..row(PREFERRED_INDEX)+73].copy_from_slice(&preferred_entry);
    list.lamports = (128+list.data.len() as u64)*6960;
    *list.data.last_mut().unwrap() = 0xa5;

    let mut g = genesis(&world,extras);
    let initialized = world.state_bytes();
    for i in 0..16 {
        let mut data = if i < 9 { initialized[i].clone() } else if i < 14 { vec![] } else { world.token_bytes() };
        if i == 1 {
            data[8] = 3;
            data.resize(1199,0);
        }
        let mut balance = g.rent.minimum_balance(data.len());
        if i == 11 { balance += 25_000_000; }
        g.accounts.insert(target(i),account(World::target_owner(i),balance,data).into());
    }
    let old_config = AccountSharedData::from(g.accounts[&target(0)].clone());
    let mut opening = Config::read(&old_config);
    opening.n[1] = opening_hwm;
    opening.n[2] = HELD;
    opening.n[9] = opening_hwm;
    g.accounts.insert(target(0),account(PROGRAM,old_config.lamports(),opening.bytes()).into());
    g.accounts.insert(target(14),account(TOKEN,g.rent.minimum_balance(165),token(authority(),HELD)).into());
    g.accounts.entry(key(2)).or_insert_with(||account(system_program::id(),SOL,vec![]).into());

    let path = Path::new(&env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap())
        .join(format!("partition-{positive_fee}-{capacity_delta}"));
    fs::create_dir(&path).unwrap();
    let leader = SlotLeader { id:key(246),vote_address:key(247) };
    let root = Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path],Some(leader));
    let (root,forks) = root.wrap_with_bank_forks_for_tests();
    let bank = Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);
    let mut clock = bank.clock();
    clock.unix_timestamp = 1_000_000;
    bank.set_sysvar_for_tests(&clock);
    let read = |key| bank.get_account(&key).unwrap();
    let at_index = |mut instruction: Instruction,index: usize| {
        instruction.data[9..].copy_from_slice(&(index as u32).to_le_bytes());
        instruction
    };
    let prepare = at_index(prepare(),ALT_INDEX);
    let prepared = execute(&bank,"partition-prepare",&tx(&bank,vec![prepare],1)).unwrap();
    assert_eq!(prepared.status,Ok(()));
    let prepared_round = read(target(1));
    let round_number = |a: &AccountSharedData, i: usize| u64at(a.data(),23+i*8);
    assert_eq!((round_number(&prepared_round,22), round_number(&prepared_round,23), round_number(&prepared_round,24)),
        (fixed_target,minimum,2));

    // SPL 2.0.3 SetPreferredValidator, Withdraw, Some(vote). The real pool
    // changes preference after PIV1 has fixed its target using the alternate.
    let preference = Instruction { program_id:JITO_PROGRAM,
        accounts:vec![meta(JITO_POOL,true,false),meta(key(2),false,true),meta(key(201),false,false)],
        data:[&[5,1,1],key(211).as_ref()].concat() };
    assert_eq!(execute(&bank,"partition-actual-preference",&tx(&bank,vec![preference],2)).unwrap().status,Ok(()));
    assert_eq!(&read(JITO_POOL).data()[348..381],[&[1],key(211).as_ref()].concat());
    assert_eq!(read(target(1)),prepared_round);

    let mut first = at_index(initiate(0),PREFERRED_INDEX);
    first.accounts[21].pubkey = source(1);
    let mut second = at_index(initiate(1),ALT_INDEX);
    second.accounts[21].pubkey = source(0);
    let keys: Vec<_> = first.accounts.iter().chain(&second.accounts).map(|m|m.pubkey).collect();
    let snapshot = || keys.iter().map(|k|(*k,bank.get_account(k))).collect::<BTreeMap<_,_>>();
    let before = snapshot();
    let old = execute(&bank,"partition-max-fill-refusal",&tx(&bank,vec![first.clone()],3)).unwrap();
    assert_eq!(old.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(6053))));
    assert_eq!(snapshot(),before);
    let prior_alternate = at_index(initiate(0),ALT_INDEX);
    let blocked = execute(&bank,"partition-preferred-required",&tx(&bank,vec![prior_alternate],4)).unwrap();
    assert_eq!(blocked.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(6046))));
    assert_eq!(snapshot(),before);
    if !prototype { return; }

    first.accounts.push(meta(source(0),false,false));
    let first_tx = tx(&bank,vec![first],5);
    let leg_a = execute(&bank,"partition-preferred-witness",&first_tx).unwrap();
    if capacity_delta == 3 {
        assert_eq!(leg_a.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(6046))));
        assert_eq!(snapshot(),before);
        assert!(!leg_a.log_messages.as_ref().unwrap().iter().any(|line|line.starts_with(&format!("Program {JITO_PROGRAM} invoke"))));
        return;
    }
    assert_eq!(leg_a.status,Ok(()));
    let q1 = minimum+1;
    let q2 = minimum;
    let native1 = redeem(q1);
    let total1 = total-native1;
    let supply1 = SUPPLY-(q1-levy(q1));
    assert_eq!(total1,supply1);
    let exact_next_minimum = (SOL..=minimum)
        .find(|amount|value(*amount-levy(*amount),total1,supply1)>=SOL).unwrap();
    assert_eq!(exact_next_minimum,minimum-u64::from(positive_fee));
    assert_eq!(read(source(1)).lamports(), STAKE_RENT+SOL+1);
    assert_eq!(u64at(read(key(201)).data(),row(PREFERRED_INDEX)), STAKE_RENT+SOL+1);
    assert_eq!(Some(read(source(0))),before[&source(0)]);

    let second_tx = tx(&bank,vec![second],6);
    let leg_b = execute(&bank,"partition-ordinary-alternate",&second_tx).unwrap();
    assert_eq!(leg_b.status,Ok(()));
    let native2 = value(q2-levy(q2),total1,supply1);
    assert_eq!(native2,SOL+u64::from(positive_fee));
    let operational_rent = g.rent.minimum_balance(LEG_SIZE)+g.rent.minimum_balance(200);
    for (i,(result,transaction,input,native,source_index)) in [
        (&leg_a,&first_tx,q1,native1,PREFERRED_INDEX),(&leg_b,&second_tx,q2,native2,ALT_INDEX),
    ].into_iter().enumerate() {
        assert!(result.executed_units<1_000_000);
        assert!(transaction.message.serialize().len()+65 <= 1232);
        let calls=&result.inner_instructions.as_ref().unwrap()[2];
        assert!(calls.iter().any(|call| transaction.message.account_keys[call.instruction.program_id_index as usize]==JITO_PROGRAM
            && call.stack_height==2 && call.instruction.data[0]==24 && u64at(&call.instruction.data,1)==input));
        assert!(calls.iter().any(|call| transaction.message.account_keys[call.instruction.program_id_index as usize]==STAKE
            && call.stack_height==2 && call.instruction.data==5_u32.to_le_bytes()));
        let receipt=read(leg(i as u64));
        let data=receipt.data();
        assert_eq!(u32::from_le_bytes(data[30..34].try_into().unwrap()),source_index as u32);
        assert_eq!((u64at(data,142),u64at(data,150),u64at(data,158),u64at(data,166),u64at(data,174),u64at(data,182)),
            (minimum,input,levy(input),input-levy(input),native,native));
        assert_eq!(u64at(read(stake(i as u64)).data(),156),native);
        assert_eq!(u64at(read(stake(i as u64)).data(),172),clock.epoch);
    }
    let fees=levy(q1)+levy(q2);
    let burned=fixed_target-fees;
    let native=native1+native2;
    let done=read(target(1));
    let counters=|i:usize|u64at(done.data(),241+i*8);
    assert_eq!([counters(0),counters(1),counters(2),counters(3),counters(4),counters(11),counters(12),counters(13)],
        [fixed_target,fees,burned,native,native,2,2,0]);
    assert_eq!(units(&read(target(14))),HELD-fixed_target);
    assert_eq!(units(&read(key(203))),units(before[&key(203)].as_ref().unwrap())+fees);
    assert_eq!(pool_ratio(&read(JITO_POOL)),(total-native,SUPPLY-burned,clock.epoch));
    assert_eq!(u64at(read(JITO_MINT).data(),36),SUPPLY-burned);
    assert_eq!(read(target(11)).lamports(),before[&target(11)].as_ref().unwrap().lamports()-2*operational_rent);
    assert_eq!(read(target(0)),*before[&target(0)].as_ref().unwrap());
    let residual=value(HELD-fixed_target,total-native,SUPPLY-burned);
    assert!(residual>=round_number(&done,26) && residual>=opening_hwm);
    assert_eq!(read(key(201)).data().last(),Some(&0xa5));
    emit(json!({"kind":"preferred_partition_verified","populated_records":RECORDS,"list_bytes":730009,
        "opening_ratio":[total,SUPPLY],"first_post_ratio":[total1,supply1],"first_input":q1,"second_input":q2,
        "first_fee":levy(q1),"second_fee":levy(q2),"first_native":native1,"second_native":native2,
        "minimum_before":minimum,"protocol_minimum_after_first":exact_next_minimum,"stored_minimum":minimum,
        "preferred_after_first":STAKE_RENT+SOL+1,"preferred_spl_threshold":STAKE_RENT+SOL+1,
        "operational_rent_per_leg":operational_rent,"hwm":opening_hwm,"residual_value":residual,
        "first_cu":leg_a.executed_units,"second_cu":leg_b.executed_units,
        "first_wire_bytes":first_tx.message.serialize().len()+65,"second_wire_bytes":second_tx.message.serialize().len()+65}));
}

#[test]
fn positive_withdrawal_fee_production_lifecycle(){
    let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();
    withdrawal_fee_lifecycle(Path::new(&path),1,0);
}

#[test]
fn ambiguous_stake_excess_two_completion_orders(){
    let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();
    fs::create_dir(&path).unwrap();
    for first in [0,1] {
        withdrawal_fee_lifecycle(&Path::new(&path).join(format!("first-{first}")),first,1);
    }
}

fn withdrawal_fee_lifecycle(path:&Path,first_leg:u64,excess:u64){
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));
    assert!(path.is_absolute());assert_eq!(path.parent().unwrap().canonicalize().unwrap(),path.parent().unwrap());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(mut w,extras)=external_world();
    // Only external genesis fee configuration changes; PIV accounts remain absent.
    let pool=w.roles.iter_mut().find(|role|role.key==JITO_POOL).unwrap();
    assert_eq!((u64at(&pool.data,365),u64at(&pool.data,373)),(1,0));put64(&mut pool.data,365,1000);put64(&mut pool.data,373,1);
    let g=genesis(&w,extras);let leader=SlotLeader{id:key(246),vote_address:key(247)};
    // Bank genesis stores these canonical account fields unchanged; retain the
    // helper's complete account (including rent_epoch) as the independent oracle.
    let mut capability_accounts=Accounts::new();
    for feature in REQUIRED_FEATURES{
        let account=AccountSharedData::from(g.accounts[&feature].clone());
        assert_eq!(account.owner(),&solana_sdk_ids::feature::id());assert!(!account.executable());
        assert_eq!(account.lamports(),g.rent.minimum_balance(account.data().len()).max(1));
        capability_accounts.insert(feature,account);
    }
    for key in [STAKE,program_data(STAKE)]{capability_accounts.insert(key,AccountSharedData::from(g.accounts[&key].clone()));}
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    assert_runtime_capabilities(&root,"root",&capability_accounts);
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let mut bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    assert_runtime_capabilities(&bank,"initial-child",&capability_accounts);
    emit(json!({"kind":"fixture","genesis_hash":g.hash().to_string(),"synthetic_external_pool":true,"synthetic_governance":true,"real_token":"8.0.0","real_pool":"2.0.3","real_stake":"5.1.0","heap_bytes":HEAP,"unsigned":true,"economic_piv_seeded":false,"profile":"positive-withdrawal-fee","withdrawal_fee_numerator":1,"withdrawal_fee_denominator":1000}));
    let initial=snapshot(&bank,"initial");for i in 0..16{assert!(!initial.contains_key(&target(i)));}
    let epoch_rewards=&initial[&sysvar::epoch_rewards::id()];
    assert_eq!(epoch_rewards,&account(sysvar::id(),g.rent.minimum_balance(81),vec![0;81]));
    emit(json!({"kind":"epoch_rewards_genesis","source":"pinned runtime genesis helper","bytes":81,"active":false,"helper_activates_features":false}));
    let(before,after)=success(&bank,"initialize",vec![w.outer.clone()],&mut nonce);
    let mut expected=before.clone();let states=w.state_bytes();for i in 0..16{let data=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};expected.insert(target(i),account(World::target_owner(i),w.target_balance(i),data));}
    debit(&mut expected,w.roles[w.payer].key,w.shortfall());expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let funding=solana_system_interface::instruction::transfer(&key(220),&target(11),50_000_000);
    let(before,after)=success(&bank,"fund-operations",vec![funding],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),50_000_000);credit(&mut expected,target(11),50_000_000);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"intake-sol",vec![deposit_sol(100*SOL)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),100*SOL);credit(&mut expected,target(9),100*SOL);let mut c=config(&before);c.n[5]+=100*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"intake-jito",vec![deposit_token(19*SOL)],&mut nonce);let mut expected=before.clone();token_delta(&mut expected,key(221),-((19*SOL) as i64));token_delta(&mut expected,target(15),(19*SOL) as i64);let mut c=config(&before);c.n[4]+=19*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"bootstrap",vec![bootstrap()],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(9),100*SOL);credit(&mut expected,target(10),100*SOL);token_delta(&mut expected,target(15),-(19*SOL as i64));token_delta(&mut expected,target(14),19*SOL as i64);let mut c=config(&before);c.n[1]=119*SOL;c.n[2]=19*SOL;c.n[3]=100*SOL;c.n[4]=0;c.n[5]=0;c.n[9]=119*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"principal-stake",vec![principal_deposit(100*SOL)],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(10),100*SOL);credit(&mut expected,key(202),100*SOL);token_delta(&mut expected,target(14),100*SOL as i64);
    let mut p=before[&JITO_POOL].data().to_vec();put64(&mut p,258,1100*SOL);put64(&mut p,266,1100*SOL);bytes(&mut expected,JITO_POOL,p);let mut mint=before[&JITO_MINT].data().to_vec();put64(&mut mint,36,1100*SOL);bytes(&mut expected,JITO_MINT,mint);let mut c=config(&before);c.n[2]=119*SOL;c.n[3]=0;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    // An external reserve donation followed by the actual SPL update changes
    // official pool value. This is a local yield stimulus, not inflation proof.
    let(before,after)=success(&bank,"external-yield-stimulus",vec![solana_system_interface::instruction::transfer(&key(220),&key(202),100*SOL),update_pool()],&mut nonce);
    let mut expected=before.clone();debit(&mut expected,key(220),100*SOL);credit(&mut expected,key(202),100*SOL);
    let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,1200*SOL);bytes(&mut expected,JITO_POOL,pool);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"guardian-heartbeat",vec![heartbeat(&w)],&mut nonce);let mut expected=before.clone();let mut reward=before[&target(3)].data().to_vec();reward[51]=1;put64(&mut reward,52,0);bytes(&mut expected,target(3),reward);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"pending-before-snapshot",vec![deposit_sol(SOL/10)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),SOL/10);credit(&mut expected,target(9),SOL/10);let mut c=config(&before);c.n[5]+=SOL/10;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"prepare-withdrawal",vec![prepare()],&mut nonce);let r=round(&after);assert_eq!(r.state,1);assert_eq!(r.seq,0);let gross=value(119*SOL,1200*SOL,1100*SOL)-119*SOL;
    assert_eq!(r.snapshot[11],gross);let htfp=value(gross,5900,10000);let team=value(gross,1950,10000);let kif=value(gross,200,10000);let compound=value(gross,1950,10000);let splitdust=gross-htfp-team-kif-compound;let outgoing=htfp+team+kif;
    assert_eq!(&r.snapshot[13..19],&[htfp,compound,team,kif,splitdust,outgoing]);assert_eq!(r.snapshot[20],SOL/10);
    let budget=outgoing-SOL/10;let target_q=119*SOL-(u128::from(119*SOL+gross-budget)*u128::from(1100*SOL)).div_ceil(u128::from(1200*SOL)) as u64;assert_eq!(r.snapshot[22],target_q);assert!(value(target_q,1200*SOL,1100*SOL)>5*SOL+SOL);
    let mut expected=before.clone();debit(&mut expected,target(9),SOL/10);credit(&mut expected,target(12),SOL/10);let mut c=config(&before);c.prepared=Some(bank.clock().unix_timestamp as u64);c.n[0]=1;write_config(&mut expected,c);bytes(&mut expected,target(1),fee_prepared_bytes(&w,bank.clock().unix_timestamp as u64,bank.slot(),bank.epoch(),gross,target_q));expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"pending-after-snapshot",vec![deposit_sol(SOL/5),deposit_token(SOL/2)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),SOL/5);credit(&mut expected,target(9),SOL/5);token_delta(&mut expected,key(221),-(SOL as i64/2));token_delta(&mut expected,target(15),SOL as i64/2);let mut c=config(&before);c.n[5]+=SOL/5;c.n[4]+=SOL/2;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    // Literal inputs independently derived from ceil fee and the fresh ratio.
    // Separate leg ceilings cost one extra token unit versus a combined quote.
    for (i,q,fee,burn,native) in [(0_u64,4_587_921_256_u64,4_587_922_u64,4_583_333_334_u64,5_000_000_000_u64),
        (1,3_303_328_742,3_303_329,3_300_025_413,3_600_027_723)]{
        if i==0{rollback(&bank,"fee-leg-late-failure",vec![initiate(i),failed_outer()],&mut nonce,Some(JITO_PROGRAM));}
        let(before,after)=success(&bank,&format!("leg-{i}"),vec![initiate(i)],&mut nonce);let prior=round(&before);let(t,s,_)=pool_ratio(&before[&JITO_POOL]);
        assert_eq!(fee,(q+999)/1000);assert_eq!(burn,q-fee);assert_eq!(native,value(burn,t,s));
        assert!(native>=SOL&&native<=5*SOL);if i==0{assert!(value(q+1-(q+1000)/1000,t,s)>5*SOL);}
        let mut expected=before.clone();debit(&mut expected,source(i as u8),native);
        let mut source_data=before[&source(i as u8)].data().to_vec();put64(&mut source_data,156,6*SOL-native);bytes(&mut expected,source(i as u8),source_data);
        let mut destination=stake_state(Some(key(210+i as u8)),native);destination[12..44].copy_from_slice(authority().as_ref());destination[44..76].copy_from_slice(authority().as_ref());put64(&mut destination,172,bank.epoch());
        expected.insert(stake(i),account(STAKE,native+STAKE_RENT,destination));let metadata_rent=g.rent.minimum_balance(LEG_SIZE);
        expected.insert(leg(i),account(PROGRAM,metadata_rent,fee_leg_bytes(i,bank.epoch(),t,s,q,fee,native)));debit(&mut expected,target(11),STAKE_RENT+metadata_rent);
        token_delta(&mut expected,target(14),-(q as i64));token_delta(&mut expected,key(203),fee as i64);
        let mut mint=before[&JITO_MINT].data().to_vec();put64(&mut mint,36,s-burn);bytes(&mut expected,JITO_MINT,mint);
        let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t-native);put64(&mut pool,266,s-burn);bytes(&mut expected,JITO_POOL,pool);
        let mut list=before[&key(201)].data().to_vec();put64(&mut list,9+i as usize*73,6*SOL+STAKE_RENT-native);bytes(&mut expected,key(201),list);
        let mut header=before[&target(1)].data().to_vec();for(j,delta)in[(0,q),(1,fee),(2,burn),(3,native),(4,native),(11,1),(12,1)]{round_cumulative(&mut header,j,prior.cumulative[j]+delta);}bytes(&mut expected,target(1),header);
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        emit(json!({"kind":"withdrawal_fee_leg","index":i,"input":q,"fee":fee,"burn":burn,"native":native,"before_total":t,"before_supply":s,
            "after_total":t-native,"after_supply":s-burn,"manager_credit":fee,"fee_numerator":1,"fee_denominator":1000,"full_account_oracle":true}));
    }
    if excess!=0 {
        let(before,after)=success(&bank,"external-withdrawal-leg-credit",
            vec![solana_system_interface::instruction::transfer(&key(220),&stake(0),excess)],&mut nonce);
        let mut expected=before.clone();debit(&mut expected,key(220),excess);credit(&mut expected,stake(0),excess);
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    }
    let assigned=snapshot(&bank,"all-legs-assigned");assert_eq!(round(&assigned).cumulative[0],target_q);assert_eq!(round(&assigned).cumulative[12],2);
    rollback(&bank,"active-finalization",vec![finalize(0)],&mut nonce,None);
    // Advance real Bank epochs/history. No PIV/external economic account writes.
    let operations_before=assigned[&target(11)].lamports();let mut finalized=0;
    // Actual Stake alone decides readiness; fourteen is the finite fixture bound.
    assert_eq!([u64at(assigned[&stake(0)].data(),156),u64at(assigned[&stake(1)].data(),156)],[5_000_000_000,3_600_027_723]);
    assert_eq!(u64at(assigned[&source(0)].data(),156)+u64at(assigned[&source(1)].data(),156),3_399_972_277);
    for i in 0..2{assert_eq!(u64at(assigned[&stake(i)].data(),164),u64::MAX);assert_eq!(u64at(assigned[&stake(i)].data(),172),0);}
    for epoch in 1..=FINALIZATION_EPOCH_BOUND{
        let slot=bank.epoch_schedule().get_first_slot_in_epoch(epoch);
        // Construct before taking the fork write lock: Bank construction itself
        // may consult the program cache and its fork graph.
        let warped=Bank::warp_from_parent(bank,leader,slot);
        let warped=forks.write().unwrap().insert(warped).clone_without_scheduler();
        assert_runtime_capabilities(&warped,"epoch-warp",&capability_accounts);
        assert_registered_cache(&warped,"epoch-warp");
        bank=Bank::new_from_parent_with_bank_forks(&forks,warped,leader,slot+1);assert_eq!(bank.epoch(),epoch);
        assert_runtime_capabilities(&bank,"epoch-child",&capability_accounts);
        assert_registered_cache(&bank,"epoch-child");
        let(before,after)=success(&bank,&format!("epoch-{epoch}-pool-update"),vec![update_validators(),update_pool()],&mut nonce);
        let mut expected=before.clone();let mut pool=before[&JITO_POOL].data().to_vec();let(t,s,_)=pool_ratio(&before[&JITO_POOL]);put64(&mut pool,274,epoch);put64(&mut pool,419,s);put64(&mut pool,427,t);bytes(&mut expected,JITO_POOL,pool);
        let mut list=before[&key(201)].data().to_vec();for i in 0..2{put64(&mut list,25+i*73,epoch);}bytes(&mut expected,key(201),list);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        if finalized==0{
            let before=snapshot(&bank,&format!("epoch-{epoch}-finalization-before"));let t=tx(&bank,vec![finalize(first_leg)],nonce);nonce+=1;let c=execute(&bank,&format!("epoch-{epoch}-first-collection"),&t).unwrap();let after=snapshot(&bank,&format!("epoch-{epoch}-finalization-after"));
            if c.status.is_err(){inactive_failure(&c,&t);let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);continue;}
            assert_finalization(&before,&after,first_leg);assert_eq!(round(&after).cumulative[13],1);
        }
        let last=1-first_leg;
        rollback(&bank,"fee-finalization-late-failure",vec![finalize(last),failed_outer()],&mut nonce,Some(STAKE));
        let(before,after)=success(&bank,"finalize-last-collected",vec![finalize(last)],&mut nonce);assert_eq!(round(&after).cumulative[13],2);
        assert_eq!(round(&after).state,2);assert_finalization(&before,&after,last);
        finalized=2;break;
    }
    assert_eq!(finalized,2,"bounded real deactivation progression must complete");
    let before_settle=snapshot(&bank,"before-settlement");let r=round(&before_settle);assert_eq!(r.cumulative[9],0);assert_eq!(r.cumulative[10],0);
    let metadata_rents=assigned[&leg(0)].lamports()+assigned[&leg(1)].lamports();
    assert_eq!(r.cumulative[7],2*STAKE_RENT);assert_eq!(r.cumulative[8],metadata_rents);
    assert_eq!(before_settle[&target(11)].lamports(),operations_before+2*STAKE_RENT+metadata_rents);
    let eligible=r.snapshot[20]+r.cumulative[5];let net=eligible.min(outgoing);let paid_h=value(net,5900,8050).min(htfp);let paid_t=value(net,1950,8050).min(team);let paid_k=value(net,200,8050).min(kif);let paid=paid_h+paid_t+paid_k;let dust=net-paid;let conservative=eligible-net;
    assert!(net<outgoing);assert_eq!(r.cumulative[14],eligible+excess);
    rollback(&bank,"settlement-late-failure",vec![settle(&w),failed_outer()],&mut nonce,Some(PROGRAM));
    let(before,after)=success(&bank,"settlement",vec![settle(&w)],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(12),paid);credit(&mut expected,w.recipients[0],paid_h);credit(&mut expected,w.recipients[1],paid_t);credit(&mut expected,target(13),paid_k);
    let mut c=config(&before);let hwm_delta=compound+splitdust+r.snapshot[21]+dust+conservative;c.n[1]+=hwm_delta;c.n[10]+=gross;c.n[11]+=paid_h;c.n[12]+=paid_t;c.n[13]+=paid_k;c.n[7]+=paid_k;c.n[15]+=compound;c.n[16]+=splitdust+r.snapshot[21]+dust+conservative;
    write_config(&mut expected,c.clone());let mut reward=before[&target(3)].data().to_vec();put64(&mut reward,60,paid_k);put64(&mut reward,68,paid_k);bytes(&mut expected,target(3),reward);
    let mut header=before[&target(1)].data().to_vec();header[11]=3;header[13]=1;round_cumulative(&mut header,15,0);
    for(j,n)in [r.settlement[0],r.settlement[1],net,paid_h,paid_t,paid_k,dust,paid,r.cumulative[14]-paid,conservative,paid_k,0,0,hwm_delta,c.n[1]].into_iter().enumerate(){round_settlement(&mut header,j,n);}bytes(&mut expected,target(1),header);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let settled=round(&after);assert_eq!(settled.state,3);assert_eq!(&settled.settlement[2..8],&[net,paid_h,paid_t,paid_k,dust,paid]);assert_eq!(settled.settlement[14],c.n[1]);
    rollback(&bank,"integration-late-failure",vec![integrate(),failed_outer()],&mut nonce,Some(TOKEN));
    let(before,after)=success(&bank,"pending-integration",vec![integrate()],&mut nonce);let mut expected=before.clone();let floor=g.rent.minimum_balance(0);let physical=before[&target(9)].lamports()-floor;let escrow=before[&target(12)].lamports()-floor;
    assert_eq!(physical,SOL/5);debit(&mut expected,target(9),physical);debit(&mut expected,target(12),escrow);credit(&mut expected,target(10),physical+escrow);token_delta(&mut expected,target(15),-(SOL as i64/2));token_delta(&mut expected,target(14),SOL as i64/2);
    let mut c=config(&before);let(t,s,_)=pool_ratio(&before[&JITO_POOL]);let contribution=c.n[5]+value(c.n[4],t,s);c.n[1]+=contribution+excess;c.n[2]=units(&expected[&target(14)]);c.n[3]=expected[&target(10)].lamports()-floor-c.n[6];c.n[4]=0;c.n[5]=0;c.n[9]+=contribution;assert!(c.n[3]+value(c.n[2],t,s)>=c.n[1]);write_config(&mut expected,c.clone());
    let mut idle=w.state_bytes()[1].clone();idle[22]=1;let summary=[0,bank.clock().unix_timestamp as u64,gross,paid,contribution,c.n[1],target_q,2,0,paid_k,0];for(i,n)in summary.into_iter().enumerate(){put64(&mut idle,23+i*8,n);}bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);

    let c=config(&after);let(t,s,_)=pool_ratio(&after[&JITO_POOL]);assert_eq!(bank.epoch(),14);
    assert_eq!((t,s),(1_191_399_972_277,1_092_116_641_253));
    assert_eq!((c.n[1],c.n[2],c.n[3]),(121_955_000_002+excess,111_608_750_002,200_000_001+excess));
    assert_eq!(c.n[3]+value(c.n[2],t,s),c.n[1]+1);assert_eq!((c.n[4],c.n[5],c.n[6],c.n[7],c.n[8],c.n[18]),(0,0,0,216_149_757,0,0));
    assert_eq!(round(&after).state,0);assert_eq!(c.n[15],2_109_545_454);
    assert_eq!(units(&after[&key(203)]),980_007_891_251);assert_eq!(u64at(after[&JITO_MINT].data(),36),s);
    for i in 0..2{assert!(!after.contains_key(&stake(i)));assert!(!after.contains_key(&leg(i)));}
    assert_runtime_capabilities(&bank,"fee-final",&capability_accounts);assert_registered_cache(&bank,"fee-final");
    let mut completion=json!({"kind":"positive_withdrawal_fee_complete","status":"PASS","transactions":nonce,"completed_rounds":1,"epoch":14,"legs":2,
        "fee_numerator":1,"fee_denominator":1000,"fixed_target":target_q,"total_fee":7_891_251,"aggregate_fee_ceiling":7_891_250,
        "burned":7_883_358_747_u64,"delegated_proceeds":8_600_027_723_u64,"net":net,"paid_htfp":paid_h,"paid_team":paid_t,"paid_kif":paid_k,
        "compound":compound,"split_dust":splitdust,"net_dust":dust,"external_reserve_appreciation":0,
        "first_collected_index":first_leg,"reserved_and_capitalized_stake_excess":excess});
    let retained=json!({"final_hwm":c.n[1],"historical_value":c.n[3]+value(c.n[2],t,s),"historical_sol":c.n[3],"historical_tokens":c.n[2],
        "pool_total":t,"pool_supply":s,"manager_tokens":units(&after[&key(203)]),"pending_sol":0,"pending_tokens":0,
        "next_yield":0,"kif_liability":216_149_757,"kif_carry":0,"kif_claimed":0,"recovered_stake_rent":4_565_760,
        "recovered_metadata_rent":5_442_720,"temporary_accounts_closed":4,"final_state":0,"full_account_oracle":true,
        "live_ready":false,"signature_verified":false,"actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","Stake5.1.0"]});
    completion.as_object_mut().unwrap().extend(retained.as_object().unwrap().clone());
    emit(completion);
    if excess!=0 {
        let existing_book=c.n[3]+value(c.n[2],t,s);
        cycle_clock(&bank,"capitalized-next-cadence",bank.clock().unix_timestamp+864_000);
        success(&bank,"capitalized-next-pool-appreciation",vec![
            solana_system_interface::instruction::transfer(&key(220),&key(202),10*SOL),
            update_pool(),deposit_sol(2*SOL)],&mut nonce);
        let(_,next)=success(&bank,"capitalized-next-cycle",vec![cycle_prepare()],&mut nonce);
        let next_round=round(&next);let(next_total,next_supply,_)=pool_ratio(&next[&JITO_POOL]);
        let new_return=value(c.n[2],next_total,next_supply)-value(c.n[2],t,s);
        assert!(new_return>0);assert_eq!(existing_book-c.n[1],1);
        assert_eq!(next_round.seq,1);assert_eq!(next_round.state,2);
        assert_eq!(next_round.snapshot[11],new_return+1);
        emit(json!({"kind":"piv01_next_cycle","first_collected_index":first_leg,
            "capitalized":excess,"new_appreciation":new_return,"preexisting_book_dust":1,
            "gross":next_round.snapshot[11]}));
    }
}

// Supported active mixed-surplus normalization. Existing profiles remain an
// exact prefix; this standalone zero-fee cycle changes no production inputs.
fn economic_normalize()->Instruction{
    Instruction{program_id:PROGRAM,data:b"PIV1RB01\x01".to_vec(),accounts:vec![
        meta(target(0),true,false),meta(target(1),false,false),meta(target(9),true,false),
        meta(target(10),true,false),meta(target(11),false,false),meta(target(12),true,false),
        meta(target(13),true,false),meta(target(14),true,false),meta(target(15),true,false),
        meta(authority(),false,false),meta(JITO_MINT,false,false),meta(system_program::id(),false,false),meta(TOKEN,false,false)]}
}
fn normalization_direct_token(destination:Pubkey,amount:u64)->Instruction{
    let mut instruction=direct_token(amount);instruction.accounts[1]=meta(destination,true,false);instruction
}
fn normalization_success(bank:&Bank,name:&str,moving:bool,nonce:&mut u32){
    let before=snapshot(bank,&format!("{name}-before"));let transaction=tx(bank,vec![economic_normalize()],*nonce);*nonce+=1;
    let committed=execute(bank,name,&transaction).unwrap();assert_eq!(committed.status,Ok(()));
    let calls=committed.inner_instructions.as_ref().unwrap().iter().flat_map(|calls|calls.iter()).collect::<Vec<_>>();
    assert_eq!(calls.len(),if moving{4}else{0});
    if moving{
        for (call,(source,amount)) in calls[..3].iter().zip([(10,11_u64),(12,13),(13,17)]){
            assert_eq!(transaction.message.account_keys[call.instruction.program_id_index as usize],system_program::id());
            let mut data=2_u32.to_le_bytes().to_vec();data.extend(amount.to_le_bytes());assert_eq!(call.instruction.data,data);
            assert_eq!(call.instruction.accounts.iter().map(|index|transaction.message.account_keys[*index as usize]).collect::<Vec<_>>(),vec![target(source),target(9)]);
        }
        let call=&calls[3].instruction;assert_eq!(transaction.message.account_keys[call.program_id_index as usize],TOKEN);
        let mut data=vec![12];data.extend(7_u64.to_le_bytes());data.push(9);assert_eq!(call.data,data);
        assert_eq!(call.accounts.iter().map(|index|transaction.message.account_keys[*index as usize]).collect::<Vec<_>>(),vec![target(14),JITO_MINT,target(15),authority()]);
    }
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before.clone();
    if moving{
        for(index,amount)in[(10,11_u64),(12,13),(13,17)]{debit(&mut expected,target(index),amount);credit(&mut expected,target(9),amount);}
        token_delta(&mut expected,target(14),-7);token_delta(&mut expected,target(15),7);
        let mut c=config(&before);c.n[5]+=60;c.n[4]+=11;write_config(&mut expected,c);
    }
    debit(&mut expected,key(242),committed.fee_details.total_fee());assert_eq!(after,expected);
    // No other Config field, round byte, historical asset, rent, KIF or reward
    // balance changes. Existing P-U and Hj-A offsets remain in actual custody.
    assert_eq!(round(&after).state,1);assert_eq!(after[&target(1)],before[&target(1)]);
    let c=config(&after);assert_eq!((c.n[1],c.n[2],c.n[3],c.n[6],c.n[7],c.n[8]),(119_000_000_000,119_000_000_000,0,0,0,0));
    assert_eq!((c.n[5],c.n[4]),(300_000_060,500_000_011));
    assert_eq!(after[&target(9)].lamports()-890_880,200_000_060);
    assert_eq!(units(&after[&target(14)]),111_108_750_001);
    let new_sol=if moving{60_u64}else{0};let new_tokens=if moving{11_u64}else{0};
    let mut payload=Sha256::digest(b"event:UntrackedBalanceReconciled")[..8].to_vec();payload.extend(target(0).as_ref());
    for amount in [new_sol,new_tokens,300_000_060,500_000_011]{payload.extend(amount.to_le_bytes());}
    let events=committed.log_messages.as_ref().unwrap().iter().filter(|line|line.starts_with("Program data: ")).collect::<Vec<_>>();
    assert_eq!(events.len(),1);assert_eq!(events[0],&format!("Program data: {}",insuff_base64(&payload)));
    emit(json!({"kind":"normalization_applied","case":name,"new_sol":new_sol,"new_tokens":new_tokens,"pending_sol":c.n[5],
        "pending_tokens":c.n[4],"physical_pending_sol":200_000_060,"principal_tokens":111_108_750_001_u64,
        "hwm":c.n[1],"kif_liability":c.n[7],"kif_carry":c.n[8],"cpi_count":calls.len(),"round_unchanged":true,
        "event_data_hex":hex(&payload),"full_account_oracle":true}));
}
#[test]
fn economic_normalization_production_lifecycle(){
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);
    assert!(path.is_absolute());assert_eq!(path.parent().unwrap().canonicalize().unwrap(),path.parent().unwrap());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(w,extras)=external_world();let g=genesis(&w,extras);let leader=SlotLeader{id:key(246),vote_address:key(247)};
    // Bank genesis stores these canonical account fields unchanged; retain the
    // helper's complete account (including rent_epoch) as the independent oracle.
    let mut capability_accounts=Accounts::new();
    for feature in REQUIRED_FEATURES{
        let account=AccountSharedData::from(g.accounts[&feature].clone());
        assert_eq!(account.owner(),&solana_sdk_ids::feature::id());assert!(!account.executable());
        assert_eq!(account.lamports(),g.rent.minimum_balance(account.data().len()).max(1));
        capability_accounts.insert(feature,account);
    }
    for key in [STAKE,program_data(STAKE)]{capability_accounts.insert(key,AccountSharedData::from(g.accounts[&key].clone()));}
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    assert_runtime_capabilities(&root,"root",&capability_accounts);
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let mut bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    assert_runtime_capabilities(&bank,"initial-child",&capability_accounts);
    emit(json!({"kind":"fixture","genesis_hash":g.hash().to_string(),"synthetic_external_pool":true,"synthetic_governance":true,"real_token":"8.0.0","real_pool":"2.0.3","real_stake":"5.1.0","heap_bytes":HEAP,"unsigned":true,"economic_piv_seeded":false,"profile":"economic-normalization"}));
    let initial=snapshot(&bank,"initial");for i in 0..16{assert!(!initial.contains_key(&target(i)));}
    let epoch_rewards=&initial[&sysvar::epoch_rewards::id()];
    assert_eq!(epoch_rewards,&account(sysvar::id(),g.rent.minimum_balance(81),vec![0;81]));
    emit(json!({"kind":"epoch_rewards_genesis","source":"pinned runtime genesis helper","bytes":81,"active":false,"helper_activates_features":false}));
    let(before,after)=success(&bank,"initialize",vec![w.outer.clone()],&mut nonce);
    let mut expected=before.clone();let states=w.state_bytes();for i in 0..16{let data=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};expected.insert(target(i),account(World::target_owner(i),w.target_balance(i),data));}
    debit(&mut expected,w.roles[w.payer].key,w.shortfall());expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let funding=solana_system_interface::instruction::transfer(&key(220),&target(11),50_000_000);
    let(before,after)=success(&bank,"fund-operations",vec![funding],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),50_000_000);credit(&mut expected,target(11),50_000_000);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"intake-sol",vec![deposit_sol(100*SOL)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),100*SOL);credit(&mut expected,target(9),100*SOL);let mut c=config(&before);c.n[5]+=100*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"intake-jito",vec![deposit_token(19*SOL)],&mut nonce);let mut expected=before.clone();token_delta(&mut expected,key(221),-((19*SOL) as i64));token_delta(&mut expected,target(15),(19*SOL) as i64);let mut c=config(&before);c.n[4]+=19*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"bootstrap",vec![bootstrap()],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(9),100*SOL);credit(&mut expected,target(10),100*SOL);token_delta(&mut expected,target(15),-(19*SOL as i64));token_delta(&mut expected,target(14),19*SOL as i64);let mut c=config(&before);c.n[1]=119*SOL;c.n[2]=19*SOL;c.n[3]=100*SOL;c.n[4]=0;c.n[5]=0;c.n[9]=119*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"principal-stake",vec![principal_deposit(100*SOL)],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(10),100*SOL);credit(&mut expected,key(202),100*SOL);token_delta(&mut expected,target(14),100*SOL as i64);
    let mut p=before[&JITO_POOL].data().to_vec();put64(&mut p,258,1100*SOL);put64(&mut p,266,1100*SOL);bytes(&mut expected,JITO_POOL,p);let mut mint=before[&JITO_MINT].data().to_vec();put64(&mut mint,36,1100*SOL);bytes(&mut expected,JITO_MINT,mint);let mut c=config(&before);c.n[2]=119*SOL;c.n[3]=0;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    // An external reserve donation followed by the actual SPL update changes
    // official pool value. This is a local yield stimulus, not inflation proof.
    let(before,after)=success(&bank,"external-yield-stimulus",vec![solana_system_interface::instruction::transfer(&key(220),&key(202),100*SOL),update_pool()],&mut nonce);
    let mut expected=before.clone();debit(&mut expected,key(220),100*SOL);credit(&mut expected,key(202),100*SOL);
    let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,1200*SOL);bytes(&mut expected,JITO_POOL,pool);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"guardian-heartbeat",vec![heartbeat(&w)],&mut nonce);let mut expected=before.clone();let mut reward=before[&target(3)].data().to_vec();reward[51]=1;put64(&mut reward,52,0);bytes(&mut expected,target(3),reward);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"pending-before-snapshot",vec![deposit_sol(SOL/10)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),SOL/10);credit(&mut expected,target(9),SOL/10);let mut c=config(&before);c.n[5]+=SOL/10;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"prepare-withdrawal",vec![prepare()],&mut nonce);let r=round(&after);assert_eq!(r.state,1);assert_eq!(r.seq,0);let gross=value(119*SOL,1200*SOL,1100*SOL)-119*SOL;
    assert_eq!(r.snapshot[11],gross);let htfp=value(gross,5900,10000);let team=value(gross,1950,10000);let kif=value(gross,200,10000);let compound=value(gross,1950,10000);let splitdust=gross-htfp-team-kif-compound;let outgoing=htfp+team+kif;
    assert_eq!(&r.snapshot[13..19],&[htfp,compound,team,kif,splitdust,outgoing]);assert_eq!(r.snapshot[20],SOL/10);
    let budget=outgoing-SOL/10;let target_q=(((u128::from(budget)+1)*u128::from(1100*SOL)-1)/u128::from(1200*SOL)) as u64;assert_eq!(r.snapshot[22],target_q);assert!(value(target_q,1200*SOL,1100*SOL)>5*SOL+SOL);
    let mut expected=before.clone();debit(&mut expected,target(9),SOL/10);credit(&mut expected,target(12),SOL/10);let mut c=config(&before);c.prepared=Some(bank.clock().unix_timestamp as u64);c.n[0]=1;write_config(&mut expected,c);bytes(&mut expected,target(1),prepared_bytes(&w,bank.clock().unix_timestamp as u64,bank.slot(),bank.epoch(),gross,target_q));expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"pending-after-snapshot",vec![deposit_sol(SOL/5),deposit_token(SOL/2)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),SOL/5);credit(&mut expected,target(9),SOL/5);token_delta(&mut expected,key(221),-(SOL as i64/2));token_delta(&mut expected,target(15),SOL as i64/2);let mut c=config(&before);c.n[5]+=SOL/5;c.n[4]+=SOL/2;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    for i in 0..2{
        let(before,after)=success(&bank,&format!("leg-{i}"),vec![initiate(i)],&mut nonce);let prior=round(&before);let r=round(&after);let(t,s,_)=pool_ratio(&before[&JITO_POOL]);
        let maximum=((((5*SOL) as u128+1)*u128::from(s)-1)/u128::from(t)) as u64;let q=(target_q-prior.cumulative[0]).min(maximum);let native=value(q,t,s);assert!(native>=SOL);
        assert_eq!(r.cumulative[0],prior.cumulative[0]+q);assert_eq!(r.cumulative[2],prior.cumulative[2]+q);assert_eq!(r.cumulative[4],prior.cumulative[4]+native);assert_eq!(r.cumulative[12],i+1);
        assert_eq!(units(&before[&target(14)])-units(&after[&target(14)]),q);assert_eq!(pool_ratio(&after[&JITO_POOL]),(t-native,s-q,bank.epoch()));
        assert_eq!(before[&source(i as u8)].lamports()-after[&source(i as u8)].lamports(),native);assert_eq!(after[&stake(i)].lamports(),native+STAKE_RENT);
        assert_eq!(u64at(after[&stake(i)].data(),172),bank.epoch());assert_eq!(before[&target(0)],after[&target(0)]);
        let mut expected=before.clone();debit(&mut expected,source(i as u8),native);
        let mut source_data=before[&source(i as u8)].data().to_vec();put64(&mut source_data,156,6*SOL-native);bytes(&mut expected,source(i as u8),source_data);
        let mut destination=stake_state(Some(key(210+i as u8)),native);destination[12..44].copy_from_slice(authority().as_ref());destination[44..76].copy_from_slice(authority().as_ref());put64(&mut destination,172,bank.epoch());
        expected.insert(stake(i),account(STAKE,native+STAKE_RENT,destination));let metadata_rent=g.rent.minimum_balance(LEG_SIZE);
        expected.insert(leg(i),account(PROGRAM,metadata_rent,leg_bytes(i,bank.epoch(),t,s,q,native,prior.snapshot[23])));debit(&mut expected,target(11),STAKE_RENT+metadata_rent);
        token_delta(&mut expected,target(14),-(q as i64));let mut mint=before[&JITO_MINT].data().to_vec();let next_supply=u64at(&mint,36)-q;put64(&mut mint,36,next_supply);bytes(&mut expected,JITO_MINT,mint);
        let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t-native);put64(&mut pool,266,s-q);bytes(&mut expected,JITO_POOL,pool);
        let mut list=before[&key(201)].data().to_vec();put64(&mut list,9+i as usize*73,6*SOL+STAKE_RENT-native);bytes(&mut expected,key(201),list);
        let mut header=before[&target(1)].data().to_vec();for(j,delta)in[(0,q),(2,q),(3,native),(4,native),(11,1),(12,1)]{round_cumulative(&mut header,j,prior.cumulative[j]+delta);}bytes(&mut expected,target(1),header);
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    }
    let assigned=snapshot(&bank,"all-legs-assigned");assert_eq!(round(&assigned).cumulative[0],target_q);assert_eq!(round(&assigned).cumulative[12],2);
    // Ordinary direct donor transfers, after both legs have consumed assigned
    // principal tokens and pending SOL has already funded the fixed escrow.
    let mut donations=vec![];
    for (index,amount) in [(10,11_u64),(12,13),(13,17),(9,19)]{
        donations.push(solana_system_interface::instruction::transfer(&key(220),&target(index),amount));
    }
    donations.push(normalization_direct_token(target(14),7));donations.push(normalization_direct_token(target(15),4));
    let(before,after)=success(&bank,"mixed-surplus-donation",donations,&mut nonce);
    let mut expected=before.clone();debit(&mut expected,key(220),60);
    for (index,amount) in [(10,11_u64),(12,13),(13,17),(9,19)]{credit(&mut expected,target(index),amount);}
    token_delta(&mut expected,key(221),-11);token_delta(&mut expected,target(14),7);token_delta(&mut expected,target(15),4);
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    assert_eq!((config(&after).n[5],config(&after).n[4]),(300_000_000,500_000_000));
    assert_eq!((round(&after).snapshot[20],round(&after).cumulative[0]),(100_000_000,7_891_249_999));
    emit(json!({"kind":"normalization_donation","phase":"WithdrawalActive","principal_sol":11,"escrow_sol":13,"kif_sol":17,
        "pending_sol":19,"principal_tokens":7,"pending_tokens":4,"new_sol":60,"new_tokens":11,
        "pending_used":100_000_000,"assigned_tokens":7_891_249_999_u64,"actual_donor_transfers":true,"full_account_oracle":true}));
    rollback(&bank,"normalization-late-failure",vec![economic_normalize(),failed_outer()],&mut nonce,Some(TOKEN));
    normalization_success(&bank,"economic-normalization",true,&mut nonce);
    normalization_success(&bank,"economic-normalization-repeat",false,&mut nonce);
    rollback(&bank,"active-finalization",vec![finalize(0)],&mut nonce,None);
    // Advance real Bank epochs/history. No PIV/external economic account writes.
    let operations_before=assigned[&target(11)].lamports();let mut finalized=0;
    // Retained zero-fee fixture: epoch13 retains active stake and epoch14 is
    // fully inactive. Actual Stake execution alone decides readiness.
    // Bind the finite bound to this fixture's actual assigned delegation totals.
    assert_eq!([u64at(assigned[&stake(0)].data(),156),u64at(assigned[&stake(1)].data(),156)],[5_000_000_000,3_608_636_361]);
    assert_eq!(u64at(assigned[&source(0)].data(),156)+u64at(assigned[&source(1)].data(),156),3_391_363_639);
    for i in 0..2{assert_eq!(u64at(assigned[&stake(i)].data(),164),u64::MAX);assert_eq!(u64at(assigned[&stake(i)].data(),172),0);}
    for epoch in 1..=FINALIZATION_EPOCH_BOUND{
        let slot=bank.epoch_schedule().get_first_slot_in_epoch(epoch);
        // Construct before taking the fork write lock: Bank construction itself
        // may consult the program cache and its fork graph.
        let warped=Bank::warp_from_parent(bank,leader,slot);
        let warped=forks.write().unwrap().insert(warped).clone_without_scheduler();
        assert_runtime_capabilities(&warped,"epoch-warp",&capability_accounts);
        assert_registered_cache(&warped,"epoch-warp");
        bank=Bank::new_from_parent_with_bank_forks(&forks,warped,leader,slot+1);assert_eq!(bank.epoch(),epoch);
        assert_runtime_capabilities(&bank,"epoch-child",&capability_accounts);
        assert_registered_cache(&bank,"epoch-child");
        let(before,after)=success(&bank,&format!("epoch-{epoch}-pool-update"),vec![update_validators(),update_pool()],&mut nonce);
        let mut expected=before.clone();let mut pool=before[&JITO_POOL].data().to_vec();let(t,s,_)=pool_ratio(&before[&JITO_POOL]);put64(&mut pool,274,epoch);put64(&mut pool,419,s);put64(&mut pool,427,t);bytes(&mut expected,JITO_POOL,pool);
        let mut list=before[&key(201)].data().to_vec();for i in 0..2{put64(&mut list,25+i*73,epoch);}bytes(&mut expected,key(201),list);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        if finalized==0{
            let before=snapshot(&bank,&format!("epoch-{epoch}-finalization-before"));let t=tx(&bank,vec![finalize(1)],nonce);nonce+=1;let c=execute(&bank,&format!("epoch-{epoch}-finalize-second"),&t).unwrap();let after=snapshot(&bank,&format!("epoch-{epoch}-finalization-after"));
            if c.status.is_err(){inactive_failure(&c,&t);let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);continue;}
            assert_finalization(&before,&after,1);assert_eq!(round(&after).cumulative[13],1);
        }
        rollback(&bank,"normalization-finalization-late-failure",vec![finalize(0),failed_outer()],&mut nonce,Some(STAKE));
        let(before,after)=success(&bank,"finalize-first",vec![finalize(0)],&mut nonce);assert_eq!(round(&after).cumulative[13],2);
        assert_eq!(round(&after).state,2);assert_finalization(&before,&after,0);
        finalized=2;break;
    }
    assert_eq!(finalized,2,"bounded real deactivation progression must complete");
    // Preserved G correctly required recovery: projected protected value was one
    // lamport below the settled HWM. This fresh success fixture adds an explicit
    // external economic stimulus, never resetting or bypassing that recovery.
    // At this exact ratio, 3 reserve lamports are the minimum needed to increase
    // the held principal token floor by 1; frozen distribution amounts stay fixed.
    let(before,after)=success(&bank,"external-reserve-appreciation",vec![solana_system_interface::instruction::transfer(&key(220),&key(202),3),update_pool()],&mut nonce);
    let mut expected=before.clone();debit(&mut expected,key(220),3);credit(&mut expected,key(202),3);
    let(t,s,_)=pool_ratio(&before[&JITO_POOL]);let q=units(&before[&target(14)]);let prior_value=value(q,t,s);
    assert_eq!((q,t,s),(111_108_750_001,1_191_391_363_639,1_092_108_750_001));
    assert_eq!(value(q,t+2,s),prior_value);assert_eq!(value(q,t+3,s),prior_value+1);
    let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t+3);bytes(&mut expected,JITO_POOL,pool);
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    assert_eq!(after[&target(1)],before[&target(1)],"frozen round remains unchanged");
    assert_eq!(value(units(&after[&target(14)]),pool_ratio(&after[&JITO_POOL]).0,s),121_209_545_456);
    let before_settle=snapshot(&bank,"before-settlement");let r=round(&before_settle);assert_eq!(r.cumulative[9],0);assert_eq!(r.cumulative[10],0);
    let metadata_rents=assigned[&leg(0)].lamports()+assigned[&leg(1)].lamports();
    assert_eq!(r.cumulative[7],2*STAKE_RENT);assert_eq!(r.cumulative[8],metadata_rents);
    assert_eq!(before_settle[&target(11)].lamports(),operations_before+2*STAKE_RENT+metadata_rents);
    let eligible=r.snapshot[20]+r.cumulative[5];let net=eligible.min(outgoing);let paid_h=value(net,5900,8050).min(htfp);let paid_t=value(net,1950,8050).min(team);let paid_k=value(net,200,8050).min(kif);let paid=paid_h+paid_t+paid_k;let dust=net-paid;let conservative=eligible-net;
    rollback(&bank,"settlement-late-failure",vec![settle(&w),failed_outer()],&mut nonce,Some(PROGRAM));
    let(before,after)=success(&bank,"settlement",vec![settle(&w)],&mut nonce);let mut expected=before.clone();debit(&mut expected,target(12),paid);credit(&mut expected,w.recipients[0],paid_h);credit(&mut expected,w.recipients[1],paid_t);credit(&mut expected,target(13),paid_k);
    let mut c=config(&before);let hwm_delta=compound+splitdust+r.snapshot[21]+dust+conservative;c.n[1]+=hwm_delta;c.n[10]+=gross;c.n[11]+=paid_h;c.n[12]+=paid_t;c.n[13]+=paid_k;c.n[7]+=paid_k;c.n[15]+=compound;c.n[16]+=splitdust+r.snapshot[21]+dust+conservative;
    write_config(&mut expected,c.clone());let mut reward=before[&target(3)].data().to_vec();put64(&mut reward,60,paid_k);put64(&mut reward,68,paid_k);bytes(&mut expected,target(3),reward);
    let mut header=before[&target(1)].data().to_vec();header[11]=3;header[13]=1;round_cumulative(&mut header,15,0);
    for(j,n)in [r.settlement[0],r.settlement[1],net,paid_h,paid_t,paid_k,dust,paid,r.cumulative[14]-paid,conservative,paid_k,0,0,hwm_delta,c.n[1]].into_iter().enumerate(){round_settlement(&mut header,j,n);}bytes(&mut expected,target(1),header);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let settled=round(&after);assert_eq!(settled.state,3);assert_eq!(&settled.settlement[2..8],&[net,paid_h,paid_t,paid_k,dust,paid]);assert_eq!(settled.settlement[14],c.n[1]);
    rollback(&bank,"integration-late-failure",vec![integrate(),failed_outer()],&mut nonce,Some(TOKEN));
    let(before,after)=success(&bank,"pending-integration",vec![integrate()],&mut nonce);let mut expected=before.clone();let floor=g.rent.minimum_balance(0);let physical=before[&target(9)].lamports()-floor;let escrow=before[&target(12)].lamports()-floor;
    assert_eq!(physical,SOL/5+60);debit(&mut expected,target(9),physical);debit(&mut expected,target(12),escrow);credit(&mut expected,target(10),physical+escrow);token_delta(&mut expected,target(15),-(SOL as i64/2+11));token_delta(&mut expected,target(14),SOL as i64/2+11);
    let mut c=config(&before);let(t,s,_)=pool_ratio(&before[&JITO_POOL]);let contribution=c.n[5]+value(c.n[4],t,s);c.n[1]+=contribution;c.n[2]=units(&expected[&target(14)]);c.n[3]=expected[&target(10)].lamports()-floor-c.n[6];c.n[4]=0;c.n[5]=0;c.n[9]+=contribution;assert!(c.n[3]+value(c.n[2],t,s)>=c.n[1]);write_config(&mut expected,c.clone());
    let mut idle=w.state_bytes()[1].clone();idle[22]=1;let summary=[0,bank.clock().unix_timestamp as u64,gross,paid,contribution,c.n[1],target_q,2,0,paid_k,0];for(i,n)in summary.into_iter().enumerate(){put64(&mut idle,23+i*8,n);}bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);

    assert_eq!(bank.epoch(),14);let c=config(&after);let(t,s,_)=pool_ratio(&after[&JITO_POOL]);
    assert_eq!((c.n[1],c.n[3],c.n[2]),(121_955_000_075,200_000_062,111_608_750_012));
    assert_eq!(contribution,845_454_617);assert_eq!(c.n[3]+value(c.n[2],t,s),c.n[1]);
    assert_eq!((c.n[4],c.n[5],c.n[6],c.n[7],c.n[8]),(0,0,0,216_363_636,0));assert_eq!(round(&after).state,0);
    for i in 0..2{assert!(!after.contains_key(&stake(i)));assert!(!after.contains_key(&leg(i)));}
    assert_runtime_capabilities(&bank,"normalization-final",&capability_accounts);assert_registered_cache(&bank,"normalization-final");
    let mut completion=json!({"kind":"economic_normalization_complete","status":"PASS","transactions":nonce,"completed_rounds":1,"epoch":14,"legs":2,
        "new_sol":60,"new_tokens":11,"normalization_cpis":4,"repeat_cpis":0,"pending_used":100_000_000,"assigned_tokens":target_q,
        "contribution":contribution,"paid_htfp":paid_h,"paid_team":paid_t,"paid_kif":paid_k,"compound":compound,"external_reserve_appreciation":3});
    let retained=json!({"final_hwm":c.n[1],"historical_value":c.n[3]+value(c.n[2],t,s),"historical_sol":c.n[3],"historical_tokens":c.n[2],
        "pool_total":t,"pool_supply":s,"pending_sol":0,"pending_tokens":0,"next_yield":0,"kif_liability":c.n[7],"kif_carry":c.n[8],"kif_claimed":0,
        "recovered_stake_rent":4_565_760,"recovered_metadata_rent":5_442_720,"temporary_accounts_closed":4,"final_state":0,"full_account_oracle":true,
        "live_ready":false,"signature_verified":false,"actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","Stake5.1.0"]});
    completion.as_object_mut().unwrap().extend(retained.as_object().unwrap().clone());emit(completion);
}

// Bounded Task 2.52 recipient-update runtime profile follows.
// Synthetic governance is declared only in genesis. The current approved action
// is not consumed by this restricted caller; this is not live Squads execution.
fn recipients_governance(w:&mut World,extras:&mut Vec<(Pubkey,AccountSharedData)>,address_policy:bool)->([Pubkey;2],Vec<Instruction>){
    let multisig=w.roles[2].key;put64(&mut w.roles[2].data,78,22);
    let recipients=if address_policy {[Pubkey::find_program_address(&[b"future-sol"],&key(236)).0,key(237)]} else {[32_u8,203].map(|index|Pubkey::find_program_address(&[b"multisig",multisig.as_ref(),b"vault",&[index]],&SQUADS).0)};
    for recipient in recipients{extras.push((recipient,account(system_program::id(),890_880,vec![])));}
    let vault_bump=Pubkey::find_program_address(&[b"multisig",multisig.as_ref(),b"vault",&[7]],&SQUADS).1;
    let actions=(20_u64..=22).map(|index|{
        let(transaction,transaction_bump)=Pubkey::find_program_address(&[b"multisig",multisig.as_ref(),b"transaction",&index.to_le_bytes()],&SQUADS);
        let(proposal,proposal_bump)=Pubkey::find_program_address(&[b"multisig",multisig.as_ref(),b"transaction",&index.to_le_bytes(),b"proposal"],&SQUADS);
        let mut roles=vec![meta(PROGRAM,false,false),meta(program_data(PROGRAM),false,false),meta(multisig,false,false),
            meta(proposal,false,false),meta(transaction,false,false),meta(w.vault,false,true),meta(sysvar::instructions::id(),false,false),
            meta(target(0),true,false),meta(target(2),false,false)];
        for i in 3..9{roles.push(meta(target(i),false,false));}roles.push(meta(sysvar::clock::id(),false,false));
        for recipient in recipients{roles.push(meta(recipient,false,false));}assert_eq!(roles.len(),18);
        let mut order:Vec<_>=(0..18).collect();order.sort_by_key(|i|match(roles[*i].is_signer,roles[*i].is_writable){(true,true)=>0,(true,false)=>1,(false,true)=>2,_=>3});
        let indices:Vec<u8>=(0..18).map(|i|order.iter().position(|p|*p==i).unwrap() as u8).collect();
        let mut transaction_data=vec![168,250,162,100,81,14,162,207];transaction_data.extend(multisig.as_ref());transaction_data.extend(key(91).as_ref());append(&mut transaction_data,index);
        transaction_data.extend([transaction_bump,7,vault_bump]);transaction_data.extend(0_u32.to_le_bytes());transaction_data.extend([1,0,1]);transaction_data.extend(18_u32.to_le_bytes());
        for i in &order{transaction_data.extend(roles[*i].pubkey.as_ref());}transaction_data.extend(1_u32.to_le_bytes());transaction_data.push(indices[0]);transaction_data.extend(18_u32.to_le_bytes());transaction_data.extend(indices);
        let payload={ let mut d=data(b"PIV1UR02",&[7]); d[8]=2; d };transaction_data.extend((payload.len() as u32).to_le_bytes());transaction_data.extend(payload);transaction_data.extend(0_u32.to_le_bytes());
        let mut proposal_data=vec![26,94,189,187,116,136,53,33];proposal_data.extend(multisig.as_ref());append(&mut proposal_data,index);
        proposal_data.push(if index==21{5}else{3});proposal_data.extend(90_i64.to_le_bytes());proposal_data.push(proposal_bump);
        let votes=if index==22{3_u32}else{4};proposal_data.extend(votes.to_le_bytes());
        for tag in 91..91+votes as u8{proposal_data.extend(key(tag).as_ref());}proposal_data.extend([0;8]);proposal_data.resize(646,0);
        for(k,d)in[(proposal,proposal_data),(transaction,transaction_data)]{extras.push((k,account(SQUADS,(128+d.len() as u64)*6960,d)));}
        let mut outer=vec![meta(multisig,false,false),meta(proposal,true,false),meta(transaction,false,false),meta(key(91),false,true)];
        outer.extend(order.into_iter().map(|i|meta(roles[i].pubkey,roles[i].is_writable||i==3,false)));
        Instruction{program_id:SQUADS,accounts:outer,data:genesis::OUTER_DATA.to_vec()}
    }).collect();(recipients,actions)
}
fn recipients_cpi(c:&solana_svm::transaction_commit_result::CommittedTransaction,t:&Transaction,w:&World,new:[Pubkey;2],index:u64){
    let multisig=w.roles[2].key;
    let transaction=Pubkey::find_program_address(&[b"multisig",multisig.as_ref(),b"transaction",&index.to_le_bytes()],&SQUADS).0;
    let proposal=Pubkey::find_program_address(&[b"multisig",multisig.as_ref(),b"transaction",&index.to_le_bytes(),b"proposal"],&SQUADS).0;
    let mut expected=vec![PROGRAM,program_data(PROGRAM),multisig,proposal,transaction,w.vault,sysvar::instructions::id(),target(0),target(2)];
    for i in 3..9{expected.push(target(i));}expected.push(sysvar::clock::id());expected.extend(new);
    let calls=c.inner_instructions.as_ref().unwrap().iter().enumerate().flat_map(|(outer,inner)|inner.iter().map(move|call|(outer,call))).collect::<Vec<_>>();
    assert_eq!(calls.len(),1,"exactly the authorized PIV call, with no nested custody CPI");
    let(outer,call)=calls[0];assert_eq!(outer,2);assert_eq!(call.stack_height,2);
    assert_eq!(t.message.account_keys[call.instruction.program_id_index as usize],PROGRAM);
    assert_eq!(call.instruction.data,{ let mut d=data(b"PIV1UR02",&[7]); d[8]=2; d });
    assert_eq!(call.instruction.accounts.iter().map(|i|t.message.account_keys[*i as usize]).collect::<Vec<_>>(),expected);
}
fn recipients_reject(bank:&Bank,name:&str,ix:&Instruction,w:&World,new:[Pubkey;2],index:u64,nonce:&mut u32){
    let before=snapshot(bank,&format!("{name}-before"));let t=tx(bank,vec![ix.clone()],*nonce);*nonce+=1;
    let c=execute(bank,name,&t).unwrap();assert_eq!(c.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(6102))));
    recipients_cpi(&c,&t,w,new,index);
    assert!(!c.log_messages.as_ref().unwrap().iter().any(|line|line.starts_with("Program data: ")));
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before;debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);
    assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));
    assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);
    emit(json!({"kind":"recipients_rejection","case":name,"transaction_index":index,"error":6102,
        "production_authenticated":true,"no_nested_cpi":true,"no_event":true,"fee_only":true,"identical_replay_no_fee":true}));
}
fn recipients_attempt(bank:&Bank,name:&str,ix:&Instruction,w:&World,new:[Pubkey;2],late_outer:bool,nonce:&mut u32){
    let before=snapshot(bank,&format!("{name}-before"));assert_eq!(round(&before).state,2);assert_eq!(round(&before).seq,0);
    let mut instructions=vec![ix.clone()];if late_outer{instructions.push(failed_outer());}let t=tx(bank,instructions,*nonce);*nonce+=1;
    let c=execute(bank,name,&t).unwrap();assert_eq!(c.status,if late_outer{Err(TransactionError::InstructionError(3,InstructionError::InvalidInstructionData))}else{Ok(())});
    recipients_cpi(&c,&t,w,new,20);
    let logs=c.log_messages.as_ref().unwrap();assert!(logs.contains(&format!("Program {PROGRAM} success")));assert!(logs.contains(&format!("Program {SQUADS} success")));
    let mut event=Sha256::digest(b"event:RecipientsUpdated")[..8].to_vec();event.extend(target(0).as_ref());event.extend(w.roles[2].key.as_ref());append(&mut event,20);
    for recipient in w.recipients.into_iter().chain(new){event.extend(recipient.as_ref());}assert_eq!(event.len(),208);
    let events=logs.iter().filter(|line|line.starts_with("Program data: ")).collect::<Vec<_>>();assert_eq!(events.len(),1);
    assert_eq!(events[0],&format!("Program data: {}",insuff_base64(&event)));
    let after=snapshot(bank,&format!("{name}-after"));let mut expected=before.clone();
    if !late_outer{let mut encoded=before[&target(0)].data().to_vec();assert_eq!(&encoded[630..662],w.recipients[0].as_ref());assert_eq!(&encoded[662..694],w.recipients[1].as_ref());
        encoded[630..662].copy_from_slice(new[0].as_ref());encoded[662..694].copy_from_slice(new[1].as_ref());bytes(&mut expected,target(0),encoded);}
    debit(&mut expected,key(242),c.fee_details.total_fee());assert_eq!(after,expected);assert_eq!(after[&target(1)],before[&target(1)]);
    if late_outer{assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));
        assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);}
    emit(json!({"kind":"recipients_attempt","case":name,"transaction_index":20,"late_outer":late_outer,"committed":!late_outer,
        "config_only":true,"round_unchanged":true,"no_nested_cpi":true,"event_verified":true,"event_data_hex":hex(&event),
        "full_account_oracle":true,"identical_replay_no_fee":late_outer}));
}
#[test]
fn recipient_updates_production_lifecycle(){run_recipient_updates(false);}
#[test]
fn address_payments_production_lifecycle(){run_recipient_updates(true);}
fn run_recipient_updates(address_policy:bool){
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);
    assert!(path.is_absolute());assert_eq!(path.parent().unwrap().canonicalize().unwrap(),path.parent().unwrap());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(mut w,mut extras)=external_world();let(new,governance)=recipients_governance(&mut w,&mut extras,address_policy);let old=w.recipients;
    if address_policy { let r=extras.iter_mut().find(|(k,_)|*k==new[1]).unwrap();r.1=account(key(238),2_000_000,vec![7,8,9]); }
    let g=genesis(&w,extras);let leader=SlotLeader{id:key(246),vote_address:key(247)};
    assert!(!address_policy || !g.accounts.contains_key(&key(236)));
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    let mut capability_accounts=Accounts::new();for feature in REQUIRED_FEATURES{capability_accounts.insert(feature,AccountSharedData::from(g.accounts[&feature].clone()));}
    for k in [STAKE,program_data(STAKE)]{capability_accounts.insert(k,AccountSharedData::from(g.accounts[&k].clone()));}
    assert_runtime_capabilities(&bank,"recipients-initial",&capability_accounts);
    emit(json!({"kind":"fixture","profile":if address_policy{"address-payments"}else{"recipient-updates"},"genesis_hash":g.hash().to_string(),"synthetic_external_pool":true,"synthetic_governance":true,
        "synthetic_clock":true,"heap_bytes":HEAP,"unsigned":true,"economic_piv_seeded":false,"proposal_consumption":false,
        "old_recipients":old.map(|k|k.to_string()),"new_recipients":new.map(|k|k.to_string()),"new_vault_indices":if address_policy{None}else{Some([32,203])}}));
    let initial=snapshot(&bank,"recipients-initial");for i in 0..16{assert!(!initial.contains_key(&target(i)));}
    if address_policy {
        let before=snapshot(&bank,"tiny-first-credit-before");let tx=tx(&bank,vec![solana_system_interface::instruction::transfer(&key(220),&key(235),1)],nonce);nonce+=1;
        let result=execute(&bank,"tiny-first-credit",&tx).unwrap();
        assert!(matches!(result.status,Err(TransactionError::InsufficientFundsForRent{..})));
        let after=snapshot(&bank,"tiny-first-credit-after");let mut expected=before;debit(&mut expected,key(242),result.fee_details.total_fee());assert_eq!(after,expected);
        assert!(bank.get_account(&key(235)).is_none());
        emit(json!({"kind":"tiny_first_credit","runtime_rejected":true,"fee_only":true,"no_piv_subsidy":true,"source":"real System transfer"}));
    }
    let(before,after)=success(&bank,"recipients-initialize",vec![w.outer.clone()],&mut nonce);let mut expected=before.clone();let states=w.state_bytes();
    for i in 0..16{let d=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};expected.insert(target(i),account(World::target_owner(i),w.target_balance(i),d));}
    debit(&mut expected,w.roles[w.payer].key,w.shortfall());expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"recipients-intake",vec![deposit_sol(SOL),deposit_token(19*SOL)],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,key(220),SOL);credit(&mut expected,target(9),SOL);token_delta(&mut expected,key(221),-(19*SOL as i64));token_delta(&mut expected,target(15),19*SOL as i64);
    let mut c=config(&before);c.n[4]=19*SOL;c.n[5]=SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"recipients-bootstrap",vec![bootstrap()],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(9),SOL);credit(&mut expected,target(10),SOL);token_delta(&mut expected,target(15),-(19*SOL as i64));token_delta(&mut expected,target(14),19*SOL as i64);
    let mut c=config(&before);c.n[1]=20*SOL;c.n[2]=19*SOL;c.n[3]=SOL;c.n[4]=0;c.n[5]=0;c.n[9]=20*SOL;
    write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let floor=g.rent.minimum_balance(0);let mut final_accounts=after;
    for cycle in 0..2_u64{
        // Change the oracle's future destination view only after the old round
        // has completed; the Bank's Config was changed by the real handler.
        if cycle==1{w.recipients=new;
            if address_policy { // Explicit between-transaction synthetic receiver evolution.
                let mut receiver=bank.get_account(&new[1]).unwrap();receiver.set_owner(key(239));receiver.set_data_from_slice(&[4,5,6]);
                bank.store_account(&new[1],&receiver);
                emit(json!({"kind":"receiver_evolution","synthetic":true,"address":new[1].to_string(),"owner_data_changed_between_transactions":true}));
            }
        }
        let prefix=format!("recipients-cycle-{cycle}");let timestamp=[1_728_000,2_592_000][cycle as usize];
        let(before,after)=success(&bank,&format!("{prefix}-yield-and-pending"),vec![solana_system_interface::instruction::transfer(&key(220),&key(202),100*SOL),update_pool(),deposit_sol(2*SOL)],&mut nonce);
        let mut expected=before.clone();debit(&mut expected,key(220),102*SOL);credit(&mut expected,key(202),100*SOL);credit(&mut expected,target(9),2*SOL);
        let(t,s,e)=pool_ratio(&before[&JITO_POOL]);assert_eq!((s,e),(1000*SOL,0));let mut pool=before[&JITO_POOL].data().to_vec();put64(&mut pool,258,t+100*SOL);bytes(&mut expected,JITO_POOL,pool);
        let mut c=config(&before);c.n[5]+=2*SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        cycle_clock(&bank,&format!("{prefix}-time"),timestamp);
        let(before,after)=success(&bank,&format!("{prefix}-prepare"),vec![cycle_prepare()],&mut nonce);let mut expected=before.clone();
        debit(&mut expected,target(9),1_529_500_000);credit(&mut expected,target(12),1_529_500_000);
        let mut c=config(&before);c.prepared=Some(timestamp as u64);c.n[0]+=1;write_config(&mut expected,c);
        bytes(&mut expected,target(1),cycle_header(&w,&before,timestamp as u64,bank.slot(),0,cycle,0,0));
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);assert_eq!(round(&after).seq,cycle);
        if cycle==0{
            recipients_reject(&bank,"recipients-executed-reject",&governance[1],&w,new,21,&mut nonce);
            recipients_reject(&bank,"recipients-votes-reject",&governance[2],&w,new,22,&mut nonce);
            recipients_attempt(&bank,"recipients-update-late-failure",&governance[0],&w,new,true,&mut nonce);
            recipients_attempt(&bank,"recipients-update-success",&governance[0],&w,new,false,&mut nonce);
            let mut wrong=settle(&w);wrong.accounts[20].pubkey=new[0];wrong.accounts[21].pubkey=new[1];
            cycle_reject(&bank,"recipients-new-keys-reject",wrong,6000,&mut nonce);
        }
        if cycle==1{rollback(&bank,"recipients-new-settlement-late-failure",vec![settle(&w),failed_outer()],&mut nonce,Some(PROGRAM));}
        let(before,after)=success(&bank,&format!("{prefix}-settle"),vec![settle(&w)],&mut nonce);let mut expected=before.clone();
        let zero=[19_000_000,28_500_000][cycle as usize];let carry=zero;
        debit(&mut expected,target(12),1_529_500_000);credit(&mut expected,w.recipients[0],1_121_000_000);credit(&mut expected,w.recipients[1],370_500_000);
        credit(&mut expected,target(13),38_000_000);debit(&mut expected,target(13),zero);credit(&mut expected,target(10),zero);
        let mut c=config(&before);c.n[1]+=370_500_000+zero;c.n[8]=carry;c.n[10]+=1_900_000_000;c.n[11]+=1_121_000_000;c.n[12]+=370_500_000;c.n[15]+=370_500_000;c.n[17]+=zero;
        write_config(&mut expected,c);bytes(&mut expected,target(1),cycle_settlement_bytes(&before,zero,carry,0));
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        assert_eq!(config(&after).prepared,Some(timestamp as u64));
        let(before,after)=success(&bank,&format!("{prefix}-integrate"),vec![integrate()],&mut nonce);let mut expected=before.clone();
        assert_eq!(before[&target(9)].lamports()-floor,470_500_000);assert_eq!(before[&target(12)].lamports(),floor);
        debit(&mut expected,target(9),470_500_000);credit(&mut expected,target(10),470_500_000);
        let mut c=config(&before);c.n[1]+=2*SOL;c.n[3]=expected[&target(10)].lamports()-floor;c.n[5]=0;c.n[9]+=2*SOL;write_config(&mut expected,c.clone());
        let mut idle=w.state_bytes()[1].clone();idle[22]=1;
        for(i,n)in [cycle,bank.clock().unix_timestamp as u64,1_900_000_000,1_529_500_000,2*SOL,c.n[1],0,0,0,0,carry].into_iter().enumerate(){put64(&mut idle,23+i*8,n);}
        bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        assert_eq!(c.n[1],[22_389_500_000,24_788_500_000][cycle as usize]);assert_eq!(c.n[3]+value(c.n[2],(1100+100*cycle)*SOL,1000*SOL),c.n[1]);
        assert_eq!(after[&target(13)].lamports()-floor,c.n[8]);
        emit(json!({"kind":"recipients_cycle","sequence":cycle,"prepared_at":timestamp,"destinations":w.recipients.map(|k|k.to_string()),
            "gross":1_900_000_000,"htfp":1_121_000_000,"team":370_500_000,"kif_current":38_000_000,"kif_zero_compound":zero,
            "kif_carry_next":carry,"liability":0,"hwm":c.n[1],"pending_sol":0,"pending_tokens":0,"full_account_oracle":true}));
        final_accounts=after;
    }
    let c=config(&final_accounts);assert_eq!(c.n,[2,24_788_500_000,19*SOL,1_988_500_000,0,0,0,0,28_500_000,24*SOL,3_800_000_000,2_242_000_000,741_000_000,0,0,741_000_000,0,47_500_000,0]);
    assert_eq!(c.prepared,Some(2_592_000));assert_eq!(c.insufficient,None);assert_eq!(round(&final_accounts).state,0);
    for recipients in [old,new]{assert_eq!(final_accounts[&recipients[0]].lamports()-g.accounts[&recipients[0]].lamports,1_121_000_000);assert_eq!(final_accounts[&recipients[1]].lamports()-g.accounts[&recipients[1]].lamports,370_500_000);}
    for index in 0..6{assert_eq!(final_accounts[&target(3+index)].data(),states[3+index]);}
    assert_eq!(final_accounts[&target(11)],account(system_program::id(),floor,vec![]));
    assert_runtime_capabilities(&bank,"recipients-final",&capability_accounts);assert_cycle_cache(&bank,"recipients-final");
    emit(json!({"kind":if address_policy{"address_payments_complete"}else{"recipient_updates_complete"},"status":"PASS","transactions":nonce,"completed_rounds":2,"updated_during_sequence":0,"later_sequence":1,
        "old_htfp_paid":1_121_000_000,"old_team_paid":370_500_000,"new_htfp_paid":1_121_000_000,"new_team_paid":370_500_000,
        "final_hwm":c.n[1],"historical_sol":c.n[3],"historical_tokens":c.n[2],"pending_sol":0,"pending_tokens":0,"kif_carry":28_500_000,"kif_liability":0,
        "zero_active_compound":47_500_000,"final_state":0,"synthetic_clock":true,"proposal_consumption":false,"live_ready":false,"signature_verified":false,
        "actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","synthetic-caller"],"stake_executed":false}));
}

// Bounded Task 2.53 guardian synchronization profile follows.
fn guardian_key(i:usize)->Pubkey{if i==0{key(97)}else{key(96-i as u8)}}
fn guardian_target(i:usize)->Pubkey{Pubkey::find_program_address(&[b"guardian-reward",guardian_key(i).as_ref(),&1_u64.to_le_bytes(),&[i as u8]],&PROGRAM).0}
fn guardian_payload()->Vec<u8>{let mut p=data(b"PIV1UG01",&[7,0]);append(&mut p,0);p.extend(key(97).as_ref());assert_eq!(p.len(),51);p}
fn guardian_current(mut ix:Instruction)->Instruction{for a in &mut ix.accounts{for i in 0..6{if a.pubkey==target(3+i){a.pubkey=guardian_target(i);break;}}}ix}
fn guardian_governance(w:&mut World,extras:&mut Vec<(Pubkey,AccountSharedData)>)->Vec<Instruction>{
    put64(&mut w.roles[2].data,78,22);extras.push((key(97),account(system_program::id(),890_880,vec![])));
    let multisig=w.roles[2].key;let vb=Pubkey::find_program_address(&[b"multisig",multisig.as_ref(),b"vault",&[7]],&SQUADS).1;
    (20_u64..=22).map(|index|{
        let(t,tb)=Pubkey::find_program_address(&[b"multisig",multisig.as_ref(),b"transaction",&index.to_le_bytes()],&SQUADS);
        let(p,pb)=Pubkey::find_program_address(&[b"multisig",multisig.as_ref(),b"transaction",&index.to_le_bytes(),b"proposal"],&SQUADS);
        let mut roles=vec![meta(PROGRAM,false,false),meta(program_data(PROGRAM),false,false),meta(multisig,false,false),meta(p,false,false),meta(t,false,false),
            meta(w.vault,false,true),meta(sysvar::instructions::id(),false,false),meta(target(0),true,false),meta(target(2),true,false)];
        for i in 3..9{roles.push(meta(target(i),false,false));}roles.push(meta(sysvar::clock::id(),false,false));
        for i in 0..6{roles.push(meta(guardian_target(i),true,false));}roles.push(meta(w.roles[w.payer].key,true,true));roles.push(meta(system_program::id(),false,false));assert_eq!(roles.len(),24);
        let mut order:Vec<_>=(0..24).collect();order.sort_by_key(|i|match(roles[*i].is_signer,roles[*i].is_writable){(true,true)=>0,(true,false)=>1,(false,true)=>2,_=>3});
        let indices:Vec<u8>=(0..24).map(|i|order.iter().position(|p|*p==i).unwrap() as u8).collect();
        let mut d=vec![168,250,162,100,81,14,162,207];d.extend(multisig.as_ref());d.extend(key(91).as_ref());append(&mut d,index);d.extend([tb,7,vb]);d.extend(0_u32.to_le_bytes());
        d.extend([2,1,8]);d.extend(24_u32.to_le_bytes());for i in &order{d.extend(roles[*i].pubkey.as_ref());}
        d.extend(1_u32.to_le_bytes());d.push(indices[0]);d.extend(24_u32.to_le_bytes());d.extend(indices);let payload=guardian_payload();d.extend((payload.len() as u32).to_le_bytes());d.extend(payload);d.extend(0_u32.to_le_bytes());
        let mut pd=vec![26,94,189,187,116,136,53,33];pd.extend(multisig.as_ref());append(&mut pd,index);pd.push(if index==21{5}else{3});pd.extend(90_i64.to_le_bytes());pd.push(pb);
        let votes=if index==22{3_u32}else{4};pd.extend(votes.to_le_bytes());for tag in [91,92,93,97].into_iter().take(votes as usize){pd.extend(key(tag).as_ref());}pd.extend([0;8]);pd.resize(646,0);
        for(k,d)in[(p,pd),(t,d)]{extras.push((k,account(SQUADS,(128+d.len() as u64)*6960,d)));}
        let mut outer=vec![meta(multisig,false,false),meta(p,true,false),meta(t,false,false),meta(key(91),false,true)];
        outer.extend(order.iter().map(|i|meta(roles[*i].pubkey,roles[*i].is_writable||*i==3,roles[*i].is_signer&&*i!=5)));
        Instruction{program_id:SQUADS,accounts:outer,data:genesis::OUTER_DATA.to_vec()}
    }).collect()
}
fn guardian_membership(bank:&Bank,w:&World){
    let before=snapshot(bank,"guardian-membership-before");let capitalization=bank.capitalization();let k=w.roles[2].key;
    let mut d=before[&k].data().to_vec();assert_eq!(u64at(&d,78),22);assert_eq!(&d[265..297],key(96).as_ref());
    put64(&mut d,86,19);d[265..297].copy_from_slice(key(97).as_ref());
    let mut replacement=before[&k].clone();replacement.set_data_from_slice(&d);bank.store_account(&k,&replacement);
    let mut expected=before.clone();expected.insert(k,replacement);let after=snapshot(bank,"guardian-membership-after");assert_eq!(after,expected);assert_eq!(bank.capitalization(),capitalization);
    emit(json!({"kind":"guardian_membership","synthetic":true,"old_guardian":key(96).to_string(),"new_guardian":key(97).to_string(),
        "slot":0,"stale_transaction_index":19,"only_multisig_data_changed":true,"historical_old_votes_proved":false,"economic_accounts_unchanged":true}));
}
fn guardian_reward_bytes(i:usize,before:&Accounts)->Vec<u8>{
    let (_,bump)=Pubkey::find_program_address(&[b"guardian-reward",guardian_key(i).as_ref(),&1_u64.to_le_bytes(),&[i as u8]],&PROGRAM);
    let mut d=vec![169,109,89,17,75,171,105,39,1,bump,i as u8];append(&mut d,1);d.extend(guardian_key(i).as_ref());
    if i!=0&&before[&target(3+i)].data()[51]==1{d.push(1);append(&mut d,u64at(before[&target(3+i)].data(),52));}else{d.push(0);}
    d.extend([0;24]);d.resize(84,0);d
}
fn guardian_sync_attempt(bank:&Bank,w:&World,ix:&Instruction,name:&str,error:Option<u32>,late:bool,nonce:&mut u32){
    let before=snapshot(bank,&format!("{name}-before"));let mut instructions=vec![ix.clone()];if late{instructions.push(failed_outer());}
    let t=tx(bank,instructions,*nonce);*nonce+=1;let c=execute(bank,name,&t).unwrap();
    assert_eq!(c.status,if let Some(code)=error{Err(TransactionError::InstructionError(2,InstructionError::Custom(code)))}else if late{Err(TransactionError::InstructionError(3,InstructionError::InvalidInstructionData))}else{Ok(())});
    let calls=c.inner_instructions.as_ref().unwrap().iter().enumerate().flat_map(|(outer,inner)|inner.iter().map(move|call|(outer,call))).collect::<Vec<_>>();
    assert_eq!(calls.len(),if error.is_some(){1}else{18});let(outer,call)=calls[0];assert_eq!(outer,2);assert_eq!(call.stack_height,2);
    assert_eq!(t.message.account_keys[call.instruction.program_id_index as usize],PROGRAM);assert_eq!(call.instruction.data,guardian_payload());
    let mut roles=vec![PROGRAM,program_data(PROGRAM),w.roles[2].key,ix.accounts[1].pubkey,ix.accounts[2].pubkey,w.vault,sysvar::instructions::id(),target(0),target(2)];
    for i in 3..9{roles.push(target(i));}roles.push(sysvar::clock::id());for i in 0..6{roles.push(guardian_target(i));}roles.extend([w.roles[w.payer].key,system_program::id()]);
    assert_eq!(call.instruction.accounts.iter().map(|i|t.message.account_keys[*i as usize]).collect::<Vec<_>>(),roles);
    let mut expected=before.clone();let mut shortfall=0;let mut ordinal=1;
    if error.is_none(){
        for i in 0..6{let k=guardian_target(i);let prior=before.get(&k).map_or(0,|a|a.lamports());let floor=1_475_520;let missing=if prior<floor{floor-prior}else{0};shortfall+=missing;
            let mut expected_calls=vec![];if missing>0{let mut b=2_u32.to_le_bytes().to_vec();append(&mut b,missing);expected_calls.push((vec![w.roles[w.payer].key,k],b));}
            let mut b=8_u32.to_le_bytes().to_vec();append(&mut b,84);expected_calls.push((vec![k],b));let mut b=1_u32.to_le_bytes().to_vec();b.extend(PROGRAM.as_ref());expected_calls.push((vec![k],b));
            for(keys,b)in expected_calls{let(outer,call)=calls[ordinal];ordinal+=1;assert_eq!(outer,2);assert_eq!(call.stack_height,3);assert_eq!(t.message.account_keys[call.instruction.program_id_index as usize],system_program::id());
                assert_eq!(call.instruction.data,b);assert_eq!(call.instruction.accounts.iter().map(|j|t.message.account_keys[*j as usize]).collect::<Vec<_>>(),keys);}
            if !late{expected.insert(k,account(PROGRAM,prior+missing,guardian_reward_bytes(i,&before)));}
        }assert_eq!(shortfall,6_486_720);assert_eq!(ordinal,18);
        let mut event=Sha256::digest(b"event:GuardianSetUpdated")[..8].to_vec();for k in[target(0),target(2),w.roles[2].key]{event.extend(k.as_ref());}
        for n in[20,0,1]{append(&mut event,n);}event.push(0);for k in[key(96),key(97),w.roles[w.payer].key]{event.extend(k.as_ref());}append(&mut event,shortfall);assert_eq!(event.len(),233);
        let events=c.log_messages.as_ref().unwrap().iter().filter(|line|line.starts_with("Program data: ")).collect::<Vec<_>>();assert_eq!(events.len(),1);assert_eq!(events[0],&format!("Program data: {}",insuff_base64(&event)));
        assert!(c.log_messages.as_ref().unwrap().contains(&format!("Program {PROGRAM} success")));
        if !late{debit(&mut expected,w.roles[w.payer].key,shortfall);let mut config=config(&before);put64(&mut config.tail,16,1);write_config(&mut expected,config);
            let mut registry=before[&target(2)].data().to_vec();put64(&mut registry,10,1);registry[18..50].copy_from_slice(key(97).as_ref());bytes(&mut expected,target(2),registry);}
        emit(json!({"kind":"guardian_sync","case":name,"late_outer":late,"committed":!late,"event_data_hex":hex(&event),"rent_funded":shortfall,
            "new_reward_count":6,"system_cpis":17,"old_rewards_unchanged":true,"round_unchanged":true,"full_account_oracle":true}));
    }else{assert!(!c.log_messages.as_ref().unwrap().iter().any(|line|line.starts_with("Program data: ")));}
    debit(&mut expected,key(242),c.fee_details.total_fee());let after=snapshot(bank,&format!("{name}-after"));assert_eq!(after,expected);
    if late||error.is_some(){assert!(matches!(execute(bank,&format!("{name}-replay"),&t),Err(TransactionError::AlreadyProcessed)));assert_eq!(snapshot(bank,&format!("{name}-replayed")),after);}
    if let Some(code)=error{emit(json!({"kind":"guardian_rejection","case":name,"error":code,"no_system_cpi":true,"fee_only":true,"identical_replay_no_fee":true}));}
}
fn guardian_activity(bank:&Bank,w:&World,index:u8,period:u64,name:&str,nonce:&mut u32){
    let mut ix=guardian_current(cycle_heartbeat(w,index));ix.accounts[9].pubkey=guardian_key(index as usize);
    let(before,after)=success(bank,name,vec![ix],nonce);let mut expected=before.clone();let k=guardian_target(index as usize);let prior=before[&k].data();let mut d=prior.to_vec();
    if prior[51]==0{d[60..84].copy_from_slice(&prior[52..76]);}d[51]=1;put64(&mut d,52,period);bytes(&mut expected,k,d);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
}

#[test]
fn guardian_synchronization_production_lifecycle(){
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);
    assert!(path.is_absolute());assert_eq!(path.parent().unwrap().canonicalize().unwrap(),path.parent().unwrap());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(mut w,mut extras)=external_world();let governance=guardian_governance(&mut w,&mut extras);
    let g=genesis(&w,extras);let leader=SlotLeader{id:key(246),vote_address:key(247)};
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    let mut capability_accounts=Accounts::new();for feature in REQUIRED_FEATURES{capability_accounts.insert(feature,AccountSharedData::from(g.accounts[&feature].clone()));}
    for k in[STAKE,program_data(STAKE)]{capability_accounts.insert(k,AccountSharedData::from(g.accounts[&k].clone()));}
    assert_runtime_capabilities(&bank,"guardian-initial",&capability_accounts);
    emit(json!({"kind":"fixture","profile":"guardian-synchronization","genesis_hash":g.hash().to_string(),"synthetic_external_pool":true,"synthetic_governance":true,
        "synthetic_clock":true,"heap_bytes":HEAP,"unsigned":true,"economic_piv_seeded":false,"proposal_consumption":false,
        "replaced_slot":0,"old_guardian":key(96).to_string(),"new_guardian":key(97).to_string(),"old_revision":0,"new_revision":1}));
    let initial=snapshot(&bank,"guardian-initial");for i in 0..16{assert!(!initial.contains_key(&target(i)));}
    let(before,after)=success(&bank,"guardian-initialize",vec![w.outer.clone()],&mut nonce);let mut expected=before.clone();let states=w.state_bytes();
    for i in 0..16{let d=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};expected.insert(target(i),account(World::target_owner(i),w.target_balance(i),d));}
    debit(&mut expected,w.roles[w.payer].key,w.shortfall());expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"guardian-intake",vec![deposit_sol(SOL),deposit_token(19*SOL)],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,key(220),SOL);credit(&mut expected,target(9),SOL);token_delta(&mut expected,key(221),-(19*SOL as i64));token_delta(&mut expected,target(15),19*SOL as i64);
    let mut c=config(&before);c.n[4]=19*SOL;c.n[5]=SOL;write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let(before,after)=success(&bank,"guardian-bootstrap",vec![bootstrap()],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(9),SOL);credit(&mut expected,target(10),SOL);token_delta(&mut expected,target(15),-(19*SOL as i64));token_delta(&mut expected,target(14),19*SOL as i64);
    let mut c=config(&before);c.n[1]=20*SOL;c.n[2]=19*SOL;c.n[3]=SOL;c.n[4]=0;c.n[5]=0;c.n[9]=20*SOL;
    write_config(&mut expected,c);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);

    let floor=g.rent.minimum_balance(0);let mut final_accounts=after;
    for cycle in 0..3_u64{
        let prefix=format!("guardian-cycle-{cycle}");let timestamp=864_000*(cycle+1);
        insuff_yield(&bank,&format!("{prefix}-yield-and-pending"),100*SOL,2*SOL,&mut nonce);
        cycle_clock(&bank,&format!("{prefix}-time"),timestamp as i64);
        if cycle==0{for index in 0..2{cycle_activity(&bank,&w,index,0,&format!("guardian-old-heartbeat-{index}"),&mut nonce);}}
        if cycle==2{for index in 0..2{guardian_activity(&bank,&w,index,1,&format!("guardian-new-period-heartbeat-{index}"),&mut nonce);}}
        let preparation=if cycle==2{guardian_current(cycle_prepare())}else{cycle_prepare()};
        let(before,after)=success(&bank,&format!("{prefix}-prepare"),vec![preparation],&mut nonce);let mut expected=before.clone();
        debit(&mut expected,target(9),1_529_500_000);credit(&mut expected,target(12),1_529_500_000);
        let mut c=config(&before);c.prepared=Some(timestamp);c.n[0]+=1;write_config(&mut expected,c);
        let mut header=cycle_header(&w,&before,timestamp,bank.slot(),0,if cycle==2{1}else{0},3,2);
        if cycle==2{let shift=usize::from(header[22])*88;put64(&mut header,465+shift,1);header[473+shift..505+shift].copy_from_slice(key(97).as_ref());}
        bytes(&mut expected,target(1),header);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        if cycle==1{
            let(before,after)=success(&bank,"guardian-reward-prefund",vec![solana_system_interface::instruction::transfer(&key(220),&guardian_target(0),1_475_591),
                solana_system_interface::instruction::transfer(&key(220),&guardian_target(1),890_880)],&mut nonce);let mut expected=before.clone();debit(&mut expected,key(220),2_366_471);
            expected.insert(guardian_target(0),account(system_program::id(),1_475_591,vec![]));expected.insert(guardian_target(1),account(system_program::id(),890_880,vec![]));
            expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
            guardian_membership(&bank,&w);
            guardian_sync_attempt(&bank,&w,&governance[1],"guardian-executed-reject",Some(6102),false,&mut nonce);
            guardian_sync_attempt(&bank,&w,&governance[2],"guardian-votes-reject",Some(6102),false,&mut nonce);
            guardian_sync_attempt(&bank,&w,&governance[0],"guardian-sync-late-failure",None,true,&mut nonce);
            guardian_sync_attempt(&bank,&w,&governance[0],"guardian-sync-success",None,false,&mut nonce);
            guardian_sync_attempt(&bank,&w,&governance[0],"guardian-stale-reject",Some(6067),false,&mut nonce);
            guardian_activity(&bank,&w,0,0,"guardian-new-late-heartbeat",&mut nonce);
        }
        let settlement=if cycle==2{guardian_current(settle(&w))}else{settle(&w)};
        let(before,after)=success(&bank,&format!("{prefix}-settle"),vec![settlement],&mut nonce);let mut expected=before.clone();
        debit(&mut expected,target(12),1_529_500_000);credit(&mut expected,w.recipients[0],1_121_000_000);credit(&mut expected,w.recipients[1],370_500_000);credit(&mut expected,target(13),38_000_000);
        let mut c=config(&before);c.n[1]+=370_500_000;c.n[7]+=38_000_000;c.n[10]+=1_900_000_000;c.n[11]+=1_121_000_000;c.n[12]+=370_500_000;c.n[13]+=38_000_000;c.n[15]+=370_500_000;
        write_config(&mut expected,c);bytes(&mut expected,target(1),cycle_settlement_bytes(&before,0,0,38_000_000));
        for i in 0..2{let k=if cycle==2{guardian_target(i)}else{target(3+i)};let mut d=before[&k].data().to_vec();assert_eq!(d[51],1);
            for offset in[60,68]{let prior=u64at(&d,offset);put64(&mut d,offset,prior+19_000_000);}bytes(&mut expected,k,d);}
        expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        if cycle==1{
            rollback(&bank,"guardian-retired-claim-late-failure",vec![claim(38_000_000),failed_outer()],&mut nonce,Some(PROGRAM));
            let(before,after)=success(&bank,"guardian-retired-claim",vec![claim(38_000_000)],&mut nonce);let mut expected=before.clone();
            debit(&mut expected,target(13),38_000_000);credit(&mut expected,key(96),38_000_000);
            let mut c=config(&before);c.n[7]-=38_000_000;c.n[14]+=38_000_000;write_config(&mut expected,c);
            let mut reward=before[&target(3)].data().to_vec();assert_eq!(u64at(&reward,60),38_000_000);put64(&mut reward,60,0);put64(&mut reward,76,38_000_000);bytes(&mut expected,target(3),reward);
            expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        }
        let(before,after)=success(&bank,&format!("{prefix}-integrate"),vec![integrate()],&mut nonce);let mut expected=before.clone();
        debit(&mut expected,target(9),470_500_000);credit(&mut expected,target(10),470_500_000);let mut c=config(&before);c.n[1]+=2*SOL;c.n[3]=expected[&target(10)].lamports()-floor;c.n[5]=0;c.n[9]+=2*SOL;write_config(&mut expected,c.clone());
        let mut idle=w.state_bytes()[1].clone();idle[22]=1;for(i,n)in[cycle,timestamp,1_900_000_000,1_529_500_000,2*SOL,c.n[1],0,0,0,38_000_000,0].into_iter().enumerate(){put64(&mut idle,23+i*8,n);}
        bytes(&mut expected,target(1),idle);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
        assert_eq!(c.n[1],20*SOL+(cycle+1)*2_370_500_000);assert_eq!(c.n[3]+value(c.n[2],(1100+100*cycle)*SOL,1000*SOL),c.n[1]);
        assert_eq!(after[&target(13)].lamports()-floor,c.n[7]);
        emit(json!({"kind":"guardian_cycle","sequence":cycle,"period":if cycle==2{1}else{0},"revision":if cycle==2{1}else{0},"active_bitmap":3,"active_count":2,
            "gross":1_900_000_000,"htfp":1_121_000_000,"team":370_500_000,"compound":370_500_000,"kif_current":38_000_000,"per_guardian":19_000_000,
            "hwm":c.n[1],"liability":c.n[7],"carry":0,"pending_sol":0,"pending_tokens":0,"full_account_oracle":true}));final_accounts=after;
    }
    let c=config(&final_accounts);assert_eq!(c.n,[3,27_111_500_000,19*SOL,2_411_500_000,0,0,0,76_000_000,0,26*SOL,5_700_000_000,3_363_000_000,1_111_500_000,114_000_000,38_000_000,1_111_500_000,0,0,0]);
    assert_eq!(u64at(&c.tail,16),1);assert_eq!(round(&final_accounts).state,0);assert_eq!(final_accounts[&target(11)],account(system_program::id(),floor,vec![]));
    assert_eq!(u64at(final_accounts[&target(3)].data(),60),0);assert_eq!(u64at(final_accounts[&target(4)].data(),60),38_000_000);
    for i in 0..6{let d=final_accounts[&guardian_target(i)].data();let offset=if d[51]==1{60}else{52};assert_eq!(u64at(d,offset),if i<2{19_000_000}else{0});
        assert_eq!(final_accounts[&guardian_target(i)].lamports(),1_475_520+if i==0{71}else{0});assert_eq!(final_accounts[&target(3+i)].lamports(),1_475_520);}
    assert_runtime_capabilities(&bank,"guardian-final",&capability_accounts);assert_cycle_cache(&bank,"guardian-final");
    let mut completion=json!({"kind":"guardian_synchronization_complete","status":"PASS","transactions":nonce,"completed_rounds":3,"updated_during_sequence":1,"later_sequence":2,
        "old_revision":0,"new_revision":1,"retired_claimed":38_000_000,"old_remaining_liability":38_000_000,"new_liability":38_000_000});
    completion.as_object_mut().unwrap().extend(json!({"final_hwm":c.n[1],"historical_sol":c.n[3],"historical_tokens":c.n[2],"pending_sol":0,"pending_tokens":0,"kif_carry":0,"kif_liability":76_000_000,
        "kif_credited":114_000_000,"rent_funded":6_486_720,"prefund_excess_retained":71,"final_state":0,"synthetic_clock":true,"proposal_consumption":false,"live_ready":false,"signature_verified":false,
        "actual_programs":["PIV1","System","Token8.0.0","SPLpool2.0.3","synthetic-caller"],"stake_executed":false}).as_object().unwrap().clone());
    emit(completion);
}

// Seeded already-earned local tuple: validates genuine runtime CPI signer delivery
// independently of unchanged earning/rotation economics covered by existing cases.
#[test]
fn pda_guardian_heartbeat_and_claim_runtime() {
    assert_eq!(env::var("RAYON_NUM_THREADS").as_deref(),Ok("1"));
    let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);assert!(path.is_absolute());assert!(!path.exists());fs::create_dir(path).unwrap();
    let(w,mut extras)=external_world();let guardian=Pubkey::find_program_address(&[b"validation-guardian"],&SQUADS).0;
    let(reward,bump)=Pubkey::find_program_address(&[b"guardian-reward",guardian.as_ref(),&0_u64.to_le_bytes(),&[0]],&PROGRAM);
    let mut states=w.state_bytes();let earned=1_000_000;
    // Slot 0 changes identity in this local genesis fixture, not through a live rotation.
    states[2][18..50].copy_from_slice(guardian.as_ref());
    states[3][9]=bump;states[3][19..51].copy_from_slice(guardian.as_ref());
    put64(&mut states[3],52,earned);put64(&mut states[3],60,earned); // None activity => compact reward counters at52/60/68.
    let mut c=Config::read(&account(PROGRAM,10_000_000,states[0].clone()));c.n[7]=earned;c.n[13]=earned;states[0]=c.bytes();
    for i in 0..16 {let k=if i==3{reward}else{target(i)};let d=if i<9{states[i].clone()}else if i<14{vec![]}else{w.token_bytes()};
        extras.push((k,account(World::target_owner(i),w.target_balance(i)+if i==13{earned}else{0},d)));}
    extras.push((guardian,account(SQUADS,2_000_000,vec![11,22,33])));
    let mut g=genesis(&w,extras);
    // Canonical sorted Squads members must correspond to the six registry keys.
    let mut multisig=g.accounts[&w.roles[2].key].clone();let mut keys=vec![guardian];keys.extend((91..96).map(key));keys.sort();
    for(i,k)in keys.iter().enumerate(){multisig.data[100+33*i..132+33*i].copy_from_slice(k.as_ref());}g.accounts.insert(w.roles[2].key,multisig);
    let leader=SlotLeader{id:key(246),vote_address:key(247)};let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);let mut nonce=0;
    let wrap=|mut ix:Instruction| {for a in &mut ix.accounts{if a.pubkey==target(3){a.pubkey=reward;}if a.pubkey==key(96){a.pubkey=guardian;a.is_signer=false;}}
        ix.accounts.push(meta(PROGRAM,false,false));let mut d=b"PIV1GP01".to_vec();d.extend(ix.data);Instruction{program_id:SQUADS,accounts:ix.accounts,data:d}};
    let heartbeat=wrap(heartbeat(&w));let(before,after)=success(&bank,"pda-heartbeat",vec![heartbeat.clone()],&mut nonce);
    assert_eq!(after[&guardian],before[&guardian]);assert_eq!(after[&reward].data()[51],1);
    let mut direct=claim(earned);direct.accounts[1].pubkey=reward;direct.accounts[3].pubkey=guardian;direct.accounts[3].is_signer=false;
    cycle_reject(&bank,"pda-missing-signature",direct,6002,&mut nonce);
    // Pause is a synthetic local fixture change solely to exercise isolated earned claims.
    let mut paused=bank.get_account(&target(0)).unwrap();let mut paused_data=paused.data().to_vec();paused_data[10]=1;paused.set_data_from_slice(&paused_data);bank.store_account(&target(0),&paused);
    let(before,after)=success(&bank,"pda-claim-paused",vec![wrap(claim(earned))],&mut nonce);let mut expected=before.clone();
    debit(&mut expected,target(13),earned);credit(&mut expected,guardian,earned);let mut c=config(&before);c.n[7]=0;c.n[14]=earned;write_config(&mut expected,c);
    let mut d=before[&reward].data().to_vec();put64(&mut d,60,0);put64(&mut d,76,earned);bytes(&mut expected,reward,d);expect_fee(&mut expected,&before,&after);assert_eq!(after,expected);
    let before=bank.get_account(&guardian).unwrap();let rejected=tx(&bank,vec![wrap(claim(earned))],nonce);let result=execute(&bank,"pda-double-claim",&rejected).unwrap();assert!(result.status.is_err());assert_eq!(bank.get_account(&guardian).unwrap(),before);
    emit(json!({"kind":"address_kif_complete","status":"PASS","seeded_earned_fixture":true,"genuine_invoke_signed":true,"program_owned_nonempty":true,"pause_claim":true,"double_claim_rejected":true,"live_ready":false}));
}

/// D-087 PROVISIONAL experiment only. Start from hash-bound actual public
/// initialized PIV/official pool bytes, not a model that chooses an initial
/// sequence. ELFs, their loader metadata, Clock, feature activation and separate
/// fee payer are explicit local Bank fixtures. No signature or live action.
#[test]
fn provisional_initial_testnet_rounding_captured_bank() {
    let program=Pubkey::from_str_const("GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux");
    let input=env::var("PIV_INITIAL_ROUNDING_CAPTURE_PATH").unwrap();
    let input_hash=env::var("PIV_INITIAL_ROUNDING_CAPTURE_SHA256").unwrap();
    let raw=fs::read(&input).unwrap();assert!(raw.len()<16*1024*1024);
    assert_eq!(format!("{:x}",Sha256::digest(&raw)),input_hash);
    let capture:Value=serde_json::from_slice(&raw).unwrap();
    assert_eq!(capture["schema"],"piv1-d087-captured-public63-bank-input-v1");
    assert_eq!(capture["responseSha256"],"ece64268280a13f7f2c76bf09b433245eaa390a757baf75c5c5dd01ed6810d3a");
    let rows=capture["accounts"].as_array().unwrap();assert_eq!(rows.len(),63);
    let mut captured=Accounts::new();
    for row in rows {
        let key=row["address"].as_str().unwrap().parse::<Pubkey>().unwrap();
        let a=&row["account"];if a.is_null(){continue;}
        let owner=a["owner"].as_str().unwrap().parse::<Pubkey>().unwrap();
        let encoded=a["dataHex"].as_str().unwrap().as_bytes();assert_eq!(encoded.len()%2,0);
        let data=encoded.chunks_exact(2).map(|b|u8::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect::<Vec<_>>();
        let mut account=account(owner,a["lamports"].as_u64().unwrap(),data);
        account.set_executable(a["executable"].as_bool().unwrap());account.set_rent_epoch(a["rentEpoch"].as_u64().unwrap());
        assert!(captured.insert(key,account).is_none());
    }
    let config_key=Pubkey::find_program_address(&[b"config"],&program).0;
    let config_data=captured[&config_key].data();let c=Config::read(&captured[&config_key]);
    assert_eq!(c.prepared,None);assert_eq!(c.insufficient,None);
    assert_eq!(&c.n[..10],&[0,10_000_000_000,0,10_000_000_000,0,0,0,0,0,10_000_000_000]);
    assert!(c.n[10..].iter().all(|n|*n==0));
    let configured=|offset:usize|Pubkey::new_from_array(config_data[offset..offset+32].try_into().unwrap());
    let fixed=[config_key,configured(374),configured(470),configured(502),configured(534),
        configured(566),configured(598),configured(406),configured(438)];
    let principal=fixed[3];let principal_token=fixed[7];let pool=configured(54);let mint=configured(150);
    let reserve=configured(118);let manager=configured(278);let referrer=configured(310);
    assert_eq!(configured(22),JITO_PROGRAM);assert_eq!(pool,JITO_POOL);assert_eq!(mint,JITO_MINT);
    assert_eq!(pool_ratio(&captured[&pool]),(4_439_319_728_702,3_309_279_700_109,1074));
    let mut roles=fixed.iter().enumerate().map(|(i,key)|meta(*key,[0,3,7].contains(&i),false)).collect::<Vec<_>>();
    roles.extend([meta(configured(342),false,false),meta(mint,true,false),meta(system_program::id(),false,false),
        meta(TOKEN,false,false),meta(JITO_PROGRAM,false,false),meta(pool,true,false),meta(configured(86),false,false),
        meta(reserve,true,false),meta(manager,true,false)]);
    if manager!=referrer{roles.push(meta(referrer,true,false));}
    roles.push(meta(withdraw(),false,false));assert!([19,20].contains(&roles.len()));
    let amount=10_000_000_000_u64;let minted=7_454_474_789_u64;
    let mut data=b"PIV1SP01\x01".to_vec();append(&mut data,amount);append(&mut data,minted);
    let stake=Instruction{program_id:program,accounts:roles,data};
    let clock_data=captured[&sysvar::clock::id()].data().to_vec();
    let rent_zero=capture["minimumBalanceZero"].as_u64().unwrap();assert_eq!(rent_zero,650_240);
    let mut g=GenesisConfig{creation_time:100,..GenesisConfig::default()};
    g.rent.lamports_per_byte=rent_zero/128;assert_eq!(g.rent.minimum_balance(0),rent_zero);
    g.fee_rate_governor.lamports_per_signature=5000;g.fee_rate_governor.target_lamports_per_signature=5000;
    g.fee_rate_governor.target_signatures_per_slot=0;g.fee_rate_governor.min_lamports_per_signature=5000;g.fee_rate_governor.max_lamports_per_signature=5000;
    for(key,account)in &captured {
        if *key==sysvar::clock::id(){continue;}
        g.accounts.insert(*key,account.clone().into());
    }
    let pd=program_data(program);let authority=Pubkey::new_from_array(captured[&pd].data()[13..45].try_into().unwrap());
    for(role,key,authority)in[("PIV",program,Some(authority)),("TOKEN",TOKEN,None),("POOL",JITO_PROGRAM,None),("STAKE",STAKE,None)] {
        loader(&mut g,role,key,authority);
    }
    for feature in REQUIRED_FEATURES{solana_runtime::genesis_utils::activate_feature(&mut g,feature);}
    solana_runtime::genesis_utils::add_genesis_epoch_rewards_account(&mut g);
    g.accounts.insert(key(242),account(system_program::id(),100*SOL,vec![]).into());
    let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);assert!(!path.exists());fs::create_dir(path).unwrap();
    let leader=SlotLeader{id:key(246),vote_address:key(247)};
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);
    let mut clock=bank.clock();clock.epoch=u64at(&clock_data,16);clock.slot=bank.slot();
    clock.epoch_start_timestamp=i64::from_le_bytes(clock_data[8..16].try_into().unwrap());
    clock.leader_schedule_epoch=u64at(&clock_data,24);clock.unix_timestamp=i64::from_le_bytes(clock_data[32..40].try_into().unwrap());
    bank.set_sysvar_for_tests(&clock);
    for key in fixed.into_iter().chain([pool,mint,reserve,manager,referrer]) {
        assert_eq!(bank.get_account(&key).as_ref(),captured.get(&key),"captured entry bytes {key}");
    }
    emit(json!({"kind":"initial_rounding_fixture","provisional":true,"captured_sha256":input_hash,
        "raw_response_sha256":capture["responseSha256"],"sequence":0,"program":program.to_string(),
        "rent_per_byte":g.rent.lamports_per_byte,"synthetic_clock":true,"unsigned":true,"live_ready":false}));
    let mut nonce=0;
    // The generic failed_outer() targets the old synthetic PROGRAM. This
    // captured fixture loads the existing Testnet identity instead.
    let failed_testnet_outer=Instruction{program_id:program,accounts:vec![],data:vec![0]};
    rollback(&bank,"initial-rounding-late-failure",vec![stake.clone(),failed_testnet_outer],&mut nonce,Some(program));
    let before=snapshot(&bank,"initial-rounding-before");let original=tx(&bank,vec![stake.clone()],nonce);nonce+=1;
    let receipt=execute(&bank,"initial-rounding-success",&original).unwrap();assert_eq!(receipt.status,Ok(()));
    let mut event=Sha256::digest(b"event:PendingSolStaked")[..8].to_vec();event.extend(config_key.as_ref());
    for n in [amount,minted,amount,amount-1]{append(&mut event,n);}
    let logs=receipt.log_messages.as_ref().unwrap();let expected_event=format!("Program data: {}",insuff_base64(&event));
    assert_eq!(logs.iter().filter(|line|line.starts_with("Program data: ")).collect::<Vec<_>>(),vec![&expected_event]);
    let calls=receipt.inner_instructions.as_ref().unwrap().iter().flatten().filter(|i|
        original.message.account_keys[i.instruction.program_id_index as usize]==JITO_PROGRAM).collect::<Vec<_>>();
    assert_eq!(calls.len(),1);let mut expected_cpi=vec![25];append(&mut expected_cpi,amount);append(&mut expected_cpi,minted);
    assert_eq!(calls[0].instruction.data,expected_cpi);
    assert_eq!(calls[0].instruction.accounts.iter().map(|i|original.message.account_keys[*i as usize]).collect::<Vec<_>>(),
        vec![pool,withdraw(),reserve,principal,principal_token,manager,referrer,mint,system_program::id(),TOKEN]);
    let after=snapshot(&bank,"initial-rounding-after");let mut expected=before.clone();
    debit(&mut expected,principal,amount);credit(&mut expected,reserve,amount);token_delta(&mut expected,principal_token,minted as i64);
    let mut pool_bytes=before[&pool].data().to_vec();put64(&mut pool_bytes,258,4_439_319_728_702+amount);put64(&mut pool_bytes,266,3_309_279_700_109+minted);bytes(&mut expected,pool,pool_bytes);
    let mut mint_bytes=before[&mint].data().to_vec();put64(&mut mint_bytes,36,3_309_279_700_109+minted);bytes(&mut expected,mint,mint_bytes);
    let mut next=Config::read(&before[&config_key]);next.n[2]=minted;next.n[3]=0;bytes(&mut expected,config_key,next.bytes());
    expect_fee(&mut expected,&before,&after);assert_eq!(after,expected,"all account bytes, rent and unrelated ledgers");
    assert_eq!(after[&principal].lamports(),rent_zero);assert_eq!(Config::read(&after[&config_key]).n[1],amount);
    assert_eq!(value(minted,4_439_319_728_702+amount,3_309_279_700_109+minted),amount-1);
    assert!(matches!(execute(&bank,"initial-rounding-identical-replay",&original),Err(TransactionError::AlreadyProcessed)));
    assert_eq!(snapshot(&bank,"initial-rounding-replayed"),after);
    let second=tx(&bank,vec![stake],nonce);let second_receipt=execute(&bank,"initial-rounding-consumed",&second).unwrap();
    assert_eq!(second_receipt.status,Err(TransactionError::InstructionError(2,InstructionError::Custom(6028))));
    assert!(second_receipt.inner_instructions.as_ref().unwrap().iter().all(|inner|inner.is_empty()));
    let second_after=snapshot(&bank,"initial-rounding-consumed-after");let mut expected=after;debit(&mut expected,key(242),5000);assert_eq!(second_after,expected);
    emit(json!({"kind":"initial_rounding_complete","status":"PASS","provisional":true,"actual_quantization_loss":1,
        "principal_hwm":amount,"contribution_value":amount,"actual_asset_value":amount-1,"minted_tokens":minted,
        "historical_sol":0,"gross_yield":0,"full_account_oracle":true,"protected_pool_cpi":true,
        "late_outer_rollback":true,"identical_replay_no_fee":true,"second_conversion_no_cpi":true,
        "synthetic_clock":true,"unsigned":true,"signature_verified":false,"live_ready":false}));
}


// One targeted replay of the real D101 EscrowFunded snapshot. Existing Bank,
// pinned SBF loaders and unsigned local payer; never an on-chain transaction.
#[test]
fn practical_captured_settlement_compute_budget() {
    let read_bound=|name:&str| {
        let raw=fs::read(env::var(format!("PIV_SETTLEMENT_{name}_PATH")).unwrap()).unwrap();
        assert!(raw.len()<16*1024*1024);
        assert_eq!(format!("{:x}",Sha256::digest(&raw)),env::var(format!("PIV_SETTLEMENT_{name}_SHA256")).unwrap());
        serde_json::from_slice::<Value>(&raw).unwrap()
    };
    let capture=read_bound("CAPTURE");let instructions=read_bound("INSTRUCTIONS");
    assert_eq!(capture["schema"],"piv1-D101-captured-settlement-bank-v1");
    let decode=|s:&str|s.as_bytes().chunks_exact(2).map(|b|u8::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect::<Vec<_>>();
    let mut captured=Accounts::new();
    for row in capture["accounts"].as_array().unwrap() {
        let a=&row["account"];if a.is_null(){continue;}
        let k=row["address"].as_str().unwrap().parse::<Pubkey>().unwrap();
        let mut v=account(a["owner"].as_str().unwrap().parse().unwrap(),a["lamports"].as_u64().unwrap(),decode(a["dataHex"].as_str().unwrap()));
        v.set_executable(a["executable"].as_bool().unwrap());v.set_rent_epoch(a["rentEpoch"].as_u64().unwrap());assert!(captured.insert(k,v).is_none());
    }
    let ixs=instructions["instructions"].as_array().unwrap().iter().map(|i|Instruction {
        program_id:i["program"].as_str().unwrap().parse().unwrap(),data:decode(i["dataHex"].as_str().unwrap()),
        accounts:i["accounts"].as_array().unwrap().iter().map(|a|meta(a["key"].as_str().unwrap().parse().unwrap(),a["writable"].as_bool().unwrap(),a["signer"].as_bool().unwrap())).collect(),
    }).collect::<Vec<_>>();
    assert_eq!(ixs.len(),4);assert_eq!(ixs[3].data,b"PIV1SD01\x01");
    let program=Pubkey::from_str_const("GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux");assert_eq!(ixs[3].program_id,program);
    let roles=ixs[3].accounts.iter().map(|a|a.pubkey).collect::<Vec<_>>();assert_eq!(roles.len(),27);
    assert!(!ixs[3].accounts[15].is_writable);assert_eq!(captured[&roles[15]].data().len(),730009);
    let clock_data=captured[&sysvar::clock::id()].data().to_vec();
    let mut g=GenesisConfig{creation_time:100,..GenesisConfig::default()};g.rent.lamports_per_byte=650240/128;
    g.fee_rate_governor.lamports_per_signature=5000;g.fee_rate_governor.target_lamports_per_signature=5000;
    g.fee_rate_governor.target_signatures_per_slot=0;g.fee_rate_governor.min_lamports_per_signature=5000;g.fee_rate_governor.max_lamports_per_signature=5000;
    for(k,a)in &captured{if *k!=sysvar::clock::id(){g.accounts.insert(*k,a.clone().into());}}
    let pd=program_data(program);let authority=Pubkey::new_from_array(captured[&pd].data()[13..45].try_into().unwrap());
    for(role,k,a)in[("PIV",program,Some(authority)),("TOKEN",TOKEN,None),("POOL",JITO_PROGRAM,None),("STAKE",STAKE,None)]{loader(&mut g,role,k,a);}
    for feature in REQUIRED_FEATURES{solana_runtime::genesis_utils::activate_feature(&mut g,feature);}
    solana_runtime::genesis_utils::add_genesis_epoch_rewards_account(&mut g);
    g.accounts.insert(key(242),account(system_program::id(),100*SOL,vec![]).into());
    let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);assert!(!path.exists());fs::create_dir(path).unwrap();
    let leader=SlotLeader{id:key(246),vote_address:key(247)};
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);
    let mut clock=bank.clock();clock.epoch=u64at(&clock_data,16);clock.slot=u64at(&clock_data,0); // Captured economic slot; local Bank slot remains 1.
    clock.epoch_start_timestamp=i64::from_le_bytes(clock_data[8..16].try_into().unwrap());clock.leader_schedule_epoch=u64at(&clock_data,24);
    clock.unix_timestamp=i64::from_le_bytes(clock_data[32..40].try_into().unwrap());bank.set_sysvar_for_tests(&clock);
    for k in &roles{if *k!=sysvar::clock::id()&&*k!=TOKEN&&*k!=JITO_PROGRAM&&*k!=system_program::id(){assert_eq!(bank.get_account(k).as_ref(),captured.get(k),"captured input {k}");}}
    let original=Transaction::new_unsigned(Message::new_with_blockhash(&ixs,Some(&key(242)),&bank.last_blockhash()));
    let result=execute(&bank,"practical-captured-settlement",&original).unwrap();assert_eq!(result.status,Ok(()));
    assert!(result.executed_units<1_400_000,"actual settlement must fit existing budget");
    // Accepted relative weights apply to net188694: floor(5900/8050)=138297,
    // floor(1950/8050)=45708, floor(200/8050)=4688; one extra dust stays protected.
    for(index,amount)in[(5,-188693_i64),(6,4688),(19,138297),(20,45708)] {
        let k=roles[index];assert_eq!(i128::from(bank.get_account(&k).unwrap().lamports())-i128::from(captured[&k].lamports()),i128::from(amount));
    }
    for index in [2,3,4,7,8,15]{let k=roles[index];assert_eq!(bank.get_account(&k).as_ref(),captured.get(&k),"protected custody/readonly input {index}");}
    let c=Config::read(&bank.get_account(&roles[0]).unwrap());assert_eq!(c.n[1],10_000_045_712);assert_eq!(c.n[5],5_000_000_000);
    assert_eq!(Round::read(&bank.get_account(&roles[1]).unwrap()).state,3);
    let inner=result.inner_instructions.as_ref().unwrap().iter().flatten().collect::<Vec<_>>();assert_eq!(inner.len(),3);
    assert!(inner.iter().all(|i|original.message.account_keys[i.instruction.program_id_index as usize]==system_program::id()));
    emit(json!({"kind":"practical_settlement_candidate_result","compute_units":result.executed_units,"budget":1400000,"snapshot_slot":capture["sourceSlot"],"actual_payouts":[138297,45708,4688],"retained_net_dust":1,"hwm":10000045712_u64,"pending":5000000000_u64,"local_unsigned_only":true,"live_upgrade_ready":false}));
}

// Same bounded Bank harness, now the actual finalized Settled opening. No RPC,
// real signature or live effect; captured economic accounts are not fabricated.
#[test]
fn practical_captured_pending_integration_compute_budget() {
    let read_bound=|name:&str| {
        let raw=fs::read(env::var(format!("PIV_INTEGRATION_{name}_PATH")).unwrap()).unwrap();
        assert!(raw.len()<16*1024*1024);
        assert_eq!(format!("{:x}",Sha256::digest(&raw)),env::var(format!("PIV_INTEGRATION_{name}_SHA256")).unwrap());
        serde_json::from_slice::<Value>(&raw).unwrap()
    };
    let capture=read_bound("CAPTURE");let instructions=read_bound("INSTRUCTIONS");
    assert_eq!(capture["schema"],"piv1-D101-captured-integration-bank-v1");
    let decode=|s:&str|s.as_bytes().chunks_exact(2).map(|b|u8::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect::<Vec<_>>();
    let mut captured=Accounts::new();
    for row in capture["accounts"].as_array().unwrap() {
        let a=&row["account"];if a.is_null(){continue;}
        let k=row["address"].as_str().unwrap().parse::<Pubkey>().unwrap();
        let mut v=account(a["owner"].as_str().unwrap().parse().unwrap(),a["lamports"].as_u64().unwrap(),decode(a["dataHex"].as_str().unwrap()));
        v.set_executable(a["executable"].as_bool().unwrap());v.set_rent_epoch(a["rentEpoch"].as_str().unwrap().parse().unwrap());assert!(captured.insert(k,v).is_none());
    }
    let ixs=instructions["instructions"].as_array().unwrap().iter().map(|i|Instruction {
        program_id:i["program"].as_str().unwrap().parse().unwrap(),data:decode(i["dataHex"].as_str().unwrap()),
        accounts:i["accounts"].as_array().unwrap().iter().map(|a|meta(a["key"].as_str().unwrap().parse().unwrap(),a["writable"].as_bool().unwrap(),a["signer"].as_bool().unwrap())).collect(),
    }).collect::<Vec<_>>();
    assert_eq!(ixs.len(),4);assert_eq!(ixs[3].data,b"PIV1IP01\x01");
    let program=Pubkey::from_str_const("GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux");assert_eq!(ixs[3].program_id,program);
    let roles=ixs[3].accounts.iter().map(|a|a.pubkey).collect::<Vec<_>>();assert_eq!(roles.len(),19);
    assert!(!ixs[3].accounts[15].is_writable);assert_eq!(captured[&roles[15]].data().len(),730009);
    let old_c=Config::read(&captured[&roles[0]]);
    assert_eq!(old_c.n[1],10_000_045_712);assert_eq!(old_c.n[5],5_000_000_000);
    assert_eq!(Round::read(&captured[&roles[1]]).state,3);
    assert_eq!(units(&captured[&roles[7]]),7_454_364_674);assert_eq!(units(&captured[&roles[8]]),0);
    assert_eq!(captured[&roles[2]].lamports()-650240,4_999_811_306);
    assert_eq!(captured[&roles[5]].lamports()-650240,1);
    let clock_data=captured[&sysvar::clock::id()].data().to_vec();
    let mut g=GenesisConfig{creation_time:100,..GenesisConfig::default()};g.rent.lamports_per_byte=650240/128;
    g.fee_rate_governor.lamports_per_signature=5000;g.fee_rate_governor.target_lamports_per_signature=5000;
    g.fee_rate_governor.target_signatures_per_slot=0;g.fee_rate_governor.min_lamports_per_signature=5000;g.fee_rate_governor.max_lamports_per_signature=5000;
    for(k,a)in &captured{if *k!=sysvar::clock::id(){g.accounts.insert(*k,a.clone().into());}}
    let pd=program_data(program);let authority=Pubkey::new_from_array(captured[&pd].data()[13..45].try_into().unwrap());
    for(role,k,a)in[("PIV",program,Some(authority)),("TOKEN",TOKEN,None),("POOL",JITO_PROGRAM,None),("STAKE",STAKE,None)]{loader(&mut g,role,k,a);}
    for feature in REQUIRED_FEATURES{solana_runtime::genesis_utils::activate_feature(&mut g,feature);}
    solana_runtime::genesis_utils::add_genesis_epoch_rewards_account(&mut g);
    for payer in [key(241),key(242)]{g.accounts.insert(payer,account(system_program::id(),100*SOL,vec![]).into());}
    let path=env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap();let path=Path::new(&path);assert!(!path.exists());fs::create_dir(path).unwrap();
    let leader=SlotLeader{id:key(246),vote_address:key(247)};
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path.to_path_buf()],Some(leader));
    let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);
    let mut clock=bank.clock();clock.epoch=u64at(&clock_data,16);clock.slot=u64at(&clock_data,0);
    clock.epoch_start_timestamp=i64::from_le_bytes(clock_data[8..16].try_into().unwrap());clock.leader_schedule_epoch=u64at(&clock_data,24);
    clock.unix_timestamp=i64::from_le_bytes(clock_data[32..40].try_into().unwrap());bank.set_sysvar_for_tests(&clock);
    // The readonly signing PDA has no funded account in the real snapshot.
    // Preserve that absence; never invent rent/funding just for this fixture.
    let initial=roles.iter().filter_map(|k|bank.get_account(k).map(|a|(*k,a))).collect::<Accounts>();
    for k in &roles{if *k!=sysvar::clock::id()&&*k!=TOKEN&&*k!=JITO_PROGRAM&&*k!=system_program::id(){assert_eq!(initial.get(k),captured.get(k),"captured input {k}");}}
    let make=|instructions:&[Instruction],payer:Pubkey|Transaction::new_unsigned(Message::new_with_blockhash(instructions,Some(&payer),&bank.last_blockhash()));
    let mut wrong=ixs.clone();wrong[3].accounts[3].pubkey=roles[2];
    let refused=execute(&bank,"practical-integration-wrong-custody",&make(&wrong,key(242))).unwrap();
    assert_eq!(refused.status,Err(TransactionError::InstructionError(3,InstructionError::Custom(6017))));
    for k in &roles{assert_eq!(bank.get_account(k).as_ref(),initial.get(k),"wrong custody has no economic effect {k}");}
    let mut late=ixs.clone();late.push(solana_system_interface::instruction::transfer(&key(242),&key(241),101*SOL));
    let rolled=execute(&bank,"practical-integration-late-rollback",&make(&late,key(242))).unwrap();
    assert!(matches!(rolled.status,Err(TransactionError::InstructionError(4,_))),"integration succeeds before deliberate outer failure");
    for k in &roles{assert_eq!(bank.get_account(k).as_ref(),initial.get(k),"real Bank atomic rollback {k}");}
    let original=make(&ixs,key(242));let result=execute(&bank,"practical-captured-integration",&original).unwrap();assert_eq!(result.status,Ok(()));
    assert!(result.executed_units<1_200_000,"practical headroom below 1.4m transaction limit");
    for(index,delta)in[(2,-4_999_811_306_i64),(3,4_999_811_307),(5,-1)] {
        let k=roles[index];assert_eq!(i128::from(bank.get_account(&k).unwrap().lamports())-i128::from(initial[&k].lamports()),i128::from(delta));
        assert_eq!(bank.get_account(&k).unwrap().data(),initial[&k].data());
    }
    for(index,k)in roles.iter().enumerate(){if ![0,1,2,3,5].contains(&index){assert_eq!(bank.get_account(k).as_ref(),initial.get(k),"no token/beneficiary/protocol effect {index}");}}
    // Every captured account outside this instruction, including beneficiaries,
    // is unchanged; synthetic executable loaders and runtime sysvars are exempt.
    for(k,a)in &captured{if !roles.contains(k)&&!a.executable()&&*a.owner()!=bpf_loader_upgradeable::id()&&*a.owner()!=sysvar::id(){assert_eq!(bank.get_account(k).as_ref(),Some(a),"unrelated captured account {k}");}}
    let c=Config::read(&bank.get_account(&roles[0]).unwrap());assert_eq!(c.n[1],15_000_045_712);assert_eq!(c.n[5],0);
    assert_eq!(c.n[3],old_c.n[3]+4_999_811_307);assert_eq!(c.n[9],old_c.n[9]+5_000_000_000);
    assert_eq!(Round::read(&bank.get_account(&roles[1]).unwrap()).state,0);assert_eq!(units(&bank.get_account(&roles[7]).unwrap()),7_454_364_674);
    let inner=result.inner_instructions.as_ref().unwrap().iter().flatten().collect::<Vec<_>>();assert_eq!(inner.len(),2);
    for(i,(source,amount))in inner.iter().zip([(roles[2],4_999_811_306_u64),(roles[5],1)]){
        assert_eq!(original.message.account_keys[i.instruction.program_id_index as usize],system_program::id());
        assert_eq!(i.instruction.accounts.iter().map(|n|original.message.account_keys[*n as usize]).collect::<Vec<_>>(),vec![source,roles[3]]);
        assert_eq!(i.instruction.data,[2_u32.to_le_bytes().as_slice(),amount.to_le_bytes().as_slice()].concat());
    }
    let integrated=roles.iter().filter_map(|k|bank.get_account(k).map(|a|(*k,a))).collect::<Accounts>();
    let replay=execute(&bank,"practical-integration-program-replay-refusal",&make(&ixs,key(241))).unwrap();
    assert_eq!(replay.status,Err(TransactionError::InstructionError(3,InstructionError::Custom(6034))),"program rejects already integrated Idle round");
    for k in &roles{assert_eq!(bank.get_account(k).as_ref(),integrated.get(k),"no second integration {k}");}
    emit(json!({"kind":"practical_integration_candidate_result","compute_units":result.executed_units,"budget":1400000,"snapshot_slot":capture["sourceSlot"],"pending_sol_moved":4999811306_u64,"escrow_dust_moved":1,"principal_sol_received":4999811307_u64,"contribution_integrated":5000000000_u64,"hwm":15000045712_u64,"jitosol_units":7454364674_u64,"round":"Idle","wrong_custody_rejected":true,"late_outer_failure_atomic_rollback":true,"program_replay_rejected":true,"local_unsigned_only":true,"live_upgrade_ready":false}));
}

/// D111 compact source-generated fixture; bounded public synthetic bytes only.
/// Reuses the existing Bank/caller/loaders. No PIV host implementation is linked.
#[test]
fn bounded_same_round_recovery_production_lifecycle(){
    use solana_sdk_ids::address_lookup_table;
    use solana_message::AddressLookupTableAccount;
    struct Reader<'a>(&'a[u8]);impl<'a> Reader<'a>{
        fn take(&mut self,n:usize)->&'a[u8]{let(v,r)=self.0.split_at(n);self.0=r;v}
        fn n(&mut self)->usize{u32::from_le_bytes(self.take(4).try_into().unwrap())as usize}
        fn key(&mut self)->Pubkey{Pubkey::new_from_array(self.take(32).try_into().unwrap())}
    }
    let raw=fs::read(env::var("PIV_RECOVERY_FIXTURE_PATH").unwrap()).unwrap();assert!(raw.len()<256*1024);
    assert_eq!(format!("{:x}",Sha256::digest(&raw)),env::var("PIV_RECOVERY_FIXTURE_SHA256").unwrap());
    let mut reader=Reader(&raw);assert_eq!(reader.take(8),b"PIVD1111");let count=reader.n();assert!(count<=64);
    let mut opening=Accounts::new();for _ in 0..count{let k=reader.key();let owner=reader.key();let lamports=u64::from_le_bytes(reader.take(8).try_into().unwrap());
        let executable=reader.take(1)[0]==1;let len=reader.n();assert!(len<=128*1024);let mut a=account(owner,lamports,reader.take(len).to_vec());a.set_executable(executable);assert!(opening.insert(k,a).is_none());}
    assert_eq!(reader.n(),5);let instructions=(0..5).map(|_|{let program_id=reader.key();let n=reader.n();assert!(n<=40);
        let accounts=(0..n).map(|_|{let pubkey=reader.key();let flags=reader.take(1)[0];assert!(flags<=3);meta(pubkey,flags&2!=0,flags&1!=0)}).collect();
        let len=reader.n();assert!(len<=128);Instruction{program_id,accounts,data:reader.take(len).to_vec()}}).collect::<Vec<_>>();assert!(reader.0.is_empty());
    let migration=&instructions[0];let collect=&instructions[1];let resume=&instructions[2];let settle_ix=&instructions[3];let integrate_ix=&instructions[4];
    // Match the retained actual Testnet validator-list allocation. Only its
    // unused capacity is expanded; initialized entries/economic facts stay exact.
    let list_key=collect.accounts[15].pubkey;let list=opening.get_mut(&list_key).unwrap();let mut list_bytes=list.data().to_vec();
    list_bytes[1..5].copy_from_slice(&10_000_u32.to_le_bytes());list_bytes.resize(730009,0);list.set_data_from_slice(&list_bytes);
    list.set_lamports((128+730009)*6960);

    let round_key=collect.accounts[1].pubkey;let config_key=collect.accounts[0].pubkey;
    let pending=collect.accounts[2].pubkey;let principal=collect.accounts[3].pubkey;let op=collect.accounts[4].pubkey;let escrow=collect.accounts[5].pubkey;
    let principal_jito=collect.accounts[7].pubkey;let pending_jito=collect.accounts[8].pubkey;let b=collect.accounts.len()-5;
    let stake_key=collect.accounts[b+4].pubkey;let metadata=collect.accounts[b+3].pubkey;
    let old_round=opening[&round_key].clone();assert_eq!(old_round.data().len(),924);assert_eq!(old_round.data()[8],2);assert_eq!(old_round.data()[11],4);
    let clock_bytes=opening[&sysvar::clock::id()].data().to_vec();
    let pd=opening[&program_data(PROGRAM)].data();let vault=Pubkey::new_from_array(pd[13..45].try_into().unwrap());
    let mut g=GenesisConfig{creation_time:100,..GenesisConfig::default()};g.rent.lamports_per_byte=6960;
    solana_runtime::genesis_utils::add_genesis_epoch_rewards_account(&mut g);
    g.fee_rate_governor.lamports_per_signature=5000;g.fee_rate_governor.target_lamports_per_signature=5000;
    g.fee_rate_governor.target_signatures_per_slot=0;g.fee_rate_governor.min_lamports_per_signature=5000;g.fee_rate_governor.max_lamports_per_signature=5000;
    for(k,a)in &opening{if a.lamports()>0&&!a.executable()&&![sysvar::instructions::id(),sysvar::clock::id(),sysvar::stake_history::id(),program_data(PROGRAM)].contains(k){g.accounts.insert(*k,a.clone().into());}}
    g.accounts.insert(key(242),account(system_program::id(),100*SOL,vec![]).into());
    for(role,k,auth)in[("PIV",PROGRAM,Some(vault)),("CALLER",SQUADS,None),("TOKEN",TOKEN,None),("POOL",JITO_PROGRAM,None),("STAKE",STAKE,None)]{loader(&mut g,role,k,auth);}
    for feature in REQUIRED_FEATURES{solana_runtime::genesis_utils::activate_feature(&mut g,feature);}
    let mut addresses=instructions.iter().flat_map(|ix|ix.accounts.iter().map(|m|m.pubkey)).collect::<Vec<_>>();addresses.sort();addresses.dedup();
    let alt_key=Pubkey::find_program_address(&[b"d111-local-alt"],&PROGRAM).0;let alt=AddressLookupTableAccount{key:alt_key,addresses};
    let mut alt_data=1_u32.to_le_bytes().to_vec();append(&mut alt_data,u64::MAX);append(&mut alt_data,0);alt_data.extend([0,0]);alt_data.extend([0;32]);alt_data.extend([0;2]);
    for k in &alt.addresses{alt_data.extend(k.as_ref());}g.accounts.insert(alt_key,account(address_lookup_table::id(),g.rent.minimum_balance(alt_data.len()),alt_data).into());
    let path=Path::new(&env::var("PIV1_BANK_ACCOUNTS_DIR").unwrap()).join("d111-recovery");fs::create_dir_all(&path).unwrap();let leader=SlotLeader{id:key(246),vote_address:key(247)};
    let root=Bank::new_with_paths_for_tests(&g,Some(bounded()),vec![path],Some(leader));let(root,forks)=root.wrap_with_bank_forks_for_tests();let bank=Bank::new_from_parent_with_bank_forks(&forks,root,leader,1);
    let mut clock=bank.clock();clock.slot=u64at(&clock_bytes,0);clock.epoch=u64at(&clock_bytes,16);clock.unix_timestamp=i64::from_le_bytes(clock_bytes[32..40].try_into().unwrap());
    // Explicit coherent synthetic history, before cache refresh. The actual
    // Stake ELF still decides inactivity; no host readiness flag is consumed.
    bank.store_account(&sysvar::stake_history::id(),&opening[&sysvar::stake_history::id()]);
    bank.set_sysvar_for_tests(&clock);
    let mut nonce=0;let config_before=bank.get_account(&config_key).unwrap();let old_balance=bank.get_account(&round_key).unwrap().lamports();let payer=migration.accounts[3].pubkey;
    // Late outer failure proves atomic migration, including external rent debit.
    let before=opening.keys().filter_map(|k|bank.get_account(k).map(|a|(*k,a))).collect::<Accounts>();
    let c=hybrid_commit(&bank,"d111-migration-late-rollback",vec![migration.clone(),failed_outer()],&alt,&mut nonce);
    assert_eq!(c.status,Err(TransactionError::InstructionError(4,InstructionError::InvalidInstructionData)));
    assert!(c.log_messages.as_ref().unwrap().contains(&format!("Program {PROGRAM} success")));
    for(k,a)in &before{assert_eq!(bank.get_account(k).as_ref(),Some(a),"rollback {k}");}
    let payer_before=bank.get_account(&payer).unwrap().lamports();
    let c=hybrid_commit(&bank,"d111-governed-v2-recovery-migration",vec![migration.clone()],&alt,&mut nonce);assert_eq!(c.status,Ok(()));
    let migrated=bank.get_account(&round_key).unwrap();assert_eq!(migrated.data().len(),1199);assert_eq!(migrated.data()[8],3);
    assert_eq!(&migrated.data()[9..924],&old_round.data()[9..924]);assert_eq!(u64at(migrated.data(),925),1);assert_eq!(u64at(migrated.data(),933),0);assert_eq!(migrated.data()[11],4);
    assert_eq!(bank.get_account(&config_key).unwrap(),config_before);assert_eq!(migrated.lamports()-old_balance,g.rent.minimum_balance(1199)-old_balance);
    assert_eq!(payer_before-bank.get_account(&payer).unwrap().lamports(),migrated.lamports()-old_balance);
    let metadata_rent=opening[&metadata].lamports();let stake_before=opening[&stake_key].lamports();let op_before=bank.get_account(&op).unwrap().lamports();let escrow_before=bank.get_account(&escrow).unwrap().lamports();
    let stake_rent=u64at(opening[&metadata].data(),198);
    // Distinct local immature-leg fixture: actual Stake must reject a full
    // withdrawal of still-effective stake. Restore only this synthetic fixture
    // after the failure; production never edits Stake or Clock for recovery.
    let original_stake=bank.get_account(&stake_key).unwrap();let original_history=opening[&sysvar::stake_history::id()].clone();
    let mut active_stake=original_stake.clone();let mut data=active_stake.data().to_vec();put64(&mut data,164,u64::MAX);active_stake.set_data_from_slice(&data);
    let mut history=original_history.clone();let mut data=history.data().to_vec();put64(&mut data,32,1_000_000_000);history.set_data_from_slice(&data);
    bank.store_account(&stake_key,&active_stake);bank.store_account(&sysvar::stake_history::id(),&history);bank.set_sysvar_for_tests(&clock);
    let before_immature=bank.get_account(&round_key).unwrap();let c=hybrid_commit(&bank,"d111-actual-stake-immature-refusal",vec![collect.clone()],&alt,&mut nonce);
    assert!(c.status.is_err());assert!(c.log_messages.as_ref().unwrap().iter().any(|l|l.starts_with(&format!("Program {STAKE} failed:"))));
    assert_eq!(bank.get_account(&round_key).unwrap(),before_immature);assert_eq!(bank.get_account(&stake_key).unwrap(),active_stake);
    assert_eq!(bank.get_account(&escrow).unwrap().lamports(),escrow_before);assert_eq!(bank.get_account(&op).unwrap().lamports(),op_before);
    bank.store_account(&stake_key,&original_stake);bank.store_account(&sysvar::stake_history::id(),&original_history);bank.set_sysvar_for_tests(&clock);
    let excess=(stake_before-stake_rent).saturating_sub(u64at(original_stake.data(),156));
    if excess!=0 {
        assert_eq!(excess,1);
        let before=opening.keys().filter_map(|k|bank.get_account(k).map(|a|(*k,a))).collect::<Accounts>();
        let c=hybrid_commit(&bank,"piv01-recovery-collection-late-rollback",vec![collect.clone(),failed_outer()],&alt,&mut nonce);
        assert_eq!(c.status,Err(TransactionError::InstructionError(4,InstructionError::InvalidInstructionData)));
        assert!(c.log_messages.as_ref().unwrap().contains(&format!("Program {PROGRAM} success")));
        for(k,a)in &before{assert_eq!(bank.get_account(k).as_ref(),Some(a),"collection rollback {k}");}
    }
    let c=hybrid_commit(&bank,"d111-permissionless-recovery-collection",vec![collect.clone()],&alt,&mut nonce);assert_eq!(c.status,Ok(()));
    assert!(bank.get_account(&stake_key).is_none());assert!(bank.get_account(&metadata).is_none());let collected=bank.get_account(&round_key).unwrap();
    assert_eq!(collected.data()[11],4);assert_eq!(u64at(collected.data(),925),2);assert_eq!(u64at(collected.data(),933),0);
    let loss=u64at(collected.data(),941);assert_eq!(loss,0,"not acknowledged yet");
    assert_eq!(bank.get_account(&config_key).unwrap(),config_before);
    let escrow_credit=bank.get_account(&escrow).unwrap().lamports()-escrow_before;
    assert_eq!(escrow_credit,stake_before-stake_rent);
    assert_eq!(bank.get_account(&op).unwrap().lamports()-op_before,metadata_rent+stake_rent);
    if excess!=0 {
        let c=hybrid_commit(&bank,"piv01-recovery-collection-replay",vec![collect.clone()],&alt,&mut nonce);
        assert!(c.status.is_err());assert_eq!(bank.get_account(&round_key).unwrap(),collected);
    }
    let c=hybrid_commit(&bank,"d111-exact-four-vote-same-round-resume",vec![resume.clone()],&alt,&mut nonce);assert_eq!(c.status,Ok(()));
    let resumed=bank.get_account(&round_key).unwrap();assert_eq!(resumed.data()[11],2);assert_eq!(u64at(resumed.data(),933),2);assert_eq!(u64at(resumed.data(),941),77);
    assert_eq!(bank.get_account(&config_key).unwrap(),config_before);
    let c=hybrid_commit(&bank,"d111-old-recovery-action-refused",vec![resume.clone()],&alt,&mut nonce);assert!(c.status.is_err());assert_eq!(bank.get_account(&round_key).unwrap(),resumed);
    let before_pending=bank.get_account(&pending).unwrap().lamports();let before_jito=units(&bank.get_account(&principal_jito).unwrap());let incoming_jito=units(&bank.get_account(&pending_jito).unwrap());
    let mut at=23;if old_round.data()[22]==1{at+=88;}
    let snapshot=core::array::from_fn::<_,27,_>(|i|u64at(old_round.data(),at+8*i));
    let eligible=snapshot[20]+snapshot[12].min(snapshot[18]-snapshot[20])+u64at(collected.data(),at+27*8+2+5*8)-77;
    let net=eligible.min(snapshot[18]);let portion=|w:u64,cap:u64|value(net,w,8050).min(cap);
    let expected_h=portion(5900,snapshot[13]);let expected_t=portion(1950,snapshot[15]);let expected_k=portion(200,snapshot[16]);
    let expected_hwm=snapshot[3]+snapshot[14]+snapshot[17]+snapshot[21]+net-expected_h-expected_t-expected_k+eligible-net;
    let h_recipient=settle_ix.accounts[b+1].pubkey;let t_recipient=settle_ix.accounts[b+2].pubkey;
    let h_before=bank.get_account(&h_recipient).unwrap().lamports();let t_before=bank.get_account(&t_recipient).unwrap().lamports();
    let bitmap_at=at+27*8+2+16*8+96+8+192;
    let bitmap=old_round.data()[bitmap_at];let active=u64::from(old_round.data()[bitmap_at+1]);assert!(active>0);
    let carry=u64at(old_round.data(),bitmap_at+10);let per_guardian=(expected_k+carry)/active;let new_liability=per_guardian*active;let new_carry=(expected_k+carry)%active;
    let kif=collect.accounts[6].pubkey;let kif_before=bank.get_account(&kif).unwrap().lamports();
    let rewards=settle_ix.accounts[b+3..b+9].iter().map(|m|(m.pubkey,bank.get_account(&m.pubkey).unwrap())).collect::<Vec<_>>();
    let c=hybrid_commit(&bank,"d111-loss-aware-production-settlement",vec![settle_ix.clone()],&alt,&mut nonce);assert_eq!(c.status,Ok(()));
    let settled=bank.get_account(&round_key).unwrap();assert_eq!(settled.data()[11],3);assert_eq!(u64at(settled.data(),941),77);
    let settled_config=Config::read(&bank.get_account(&config_key).unwrap());
    let hwm=settled_config.n[1];assert_eq!(hwm,expected_hwm);
    assert_eq!(bank.get_account(&kif).unwrap().lamports()-kif_before,expected_k);
    assert_eq!(settled_config.n[7],Config::read(&config_before).n[7]+new_liability);assert_eq!(settled_config.n[8],new_carry);
    for(i,(k,old))in rewards.iter().enumerate(){let new=bank.get_account(k).unwrap();let credit=if bitmap&(1<<i)!=0{per_guardian}else{0};
        let counters=52+if old.data()[51]==1{8}else{0};
        assert_eq!(u64at(new.data(),counters+8),u64at(old.data(),counters+8)+credit);
        assert_eq!(u64at(new.data(),counters+16),u64at(old.data(),counters+16));
        assert_eq!(u64at(new.data(),counters),u64at(old.data(),counters)+credit);}

    assert_eq!(bank.get_account(&h_recipient).unwrap().lamports()-h_before,expected_h);assert_eq!(bank.get_account(&t_recipient).unwrap().lamports()-t_before,expected_t);
    let contribution=Config::read(&config_before).n[5];
    let before_principal=bank.get_account(&principal).unwrap().lamports();let remaining_escrow=bank.get_account(&escrow).unwrap().lamports()-g.rent.minimum_balance(0);
    let(t,s,_)=pool_ratio(&bank.get_account(&JITO_POOL).unwrap());let full_contribution=contribution+value(incoming_jito,t,s);
    assert_eq!(remaining_escrow,net-expected_h-expected_t-expected_k+eligible-net+excess);
    if excess!=0 {
        let before=opening.keys().filter_map(|k|bank.get_account(k).map(|a|(*k,a))).collect::<Accounts>();
        let c=hybrid_commit(&bank,"piv01-recovery-capitalization-late-rollback",vec![integrate_ix.clone(),failed_outer()],&alt,&mut nonce);
        assert_eq!(c.status,Err(TransactionError::InstructionError(4,InstructionError::InvalidInstructionData)));
        assert!(c.log_messages.as_ref().unwrap().contains(&format!("Program {PROGRAM} success")));
        for(k,a)in &before{assert_eq!(bank.get_account(k).as_ref(),Some(a),"capitalization rollback {k}");}
    }
    let c=hybrid_commit(&bank,"d111-full-pending-integration-idle",vec![integrate_ix.clone()],&alt,&mut nonce);assert_eq!(c.status,Ok(()));
    let idle=bank.get_account(&round_key).unwrap();assert_eq!(idle.data()[11],0);assert_eq!(idle.data()[924],0);assert_eq!(idle.data()[925],1);assert_eq!(u64at(idle.data(),934),77);
    assert_eq!(Config::read(&bank.get_account(&config_key).unwrap()).n[1],hwm+full_contribution+excess);
    assert_eq!(units(&bank.get_account(&principal_jito).unwrap()),before_jito+incoming_jito);
    assert_eq!(bank.get_account(&principal).unwrap().lamports()-before_principal,before_pending-g.rent.minimum_balance(0)+remaining_escrow);
    assert_eq!(bank.get_account(&escrow).unwrap().lamports(),g.rent.minimum_balance(0));assert_eq!(bank.get_account(&pending).unwrap().lamports(),g.rent.minimum_balance(0));
    let c=hybrid_commit(&bank,"d111-integration-replay-refused",vec![integrate_ix.clone()],&alt,&mut nonce);assert!(c.status.is_err());assert_eq!(bank.get_account(&round_key).unwrap(),idle);
    emit(json!({"kind":"d111_complete_local_lifecycle","synthetic_governance":true,"public_execution":false,"full_v2_prefix_preserved":true,"round_receipts_hex":[hex(migrated.data()),hex(collected.data()),hex(resumed.data()),hex(settled.data()),hex(idle.data())],
        "loss":77,"reserved_and_capitalized_stake_excess":excess,"final_hwm":hwm+full_contribution+excess,"old_jito_units":before_jito,"new_jito_units":before_jito+incoming_jito,
        "metadata_rent":metadata_rent,"stake_account_before":stake_before,"op_credit":bank.get_account(&op).unwrap().lamports()-op_before,
        "escrow_collection_credit":escrow_credit,"escrow_before":escrow_before,"stake_rent":stake_rent,"payer":payer.to_string()}));
}
