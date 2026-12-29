'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const h = require('./hybrid-instructions.cjs');
const {PublicKey, IDS} = require('./initializer-plan.cjs');
const address = n => new PublicKey(Buffer.alloc(32, n)).toBase58();
const fixture = () => ({cluster: 'testnet', programId: h.PROGRAM,
  protocol: {validatorList: address(231), reserve: address(232), managerFee: address(233), referrer: address(234)},
  currentGuardians: {registryRevision: '0', guardianKeys: [101, 102, 103, 104, 105, 106].map(address)}});

test('direct preparation reproduces the nine-byte wire and the native writable/signing boundary', () => {
  assert.throws(() => h.verifySources(), /source binding/);
  assert.throws(() => h.verifySources('rounding-v3'), /source binding/);
  assert.throws(() => h.verifySources('release-testnet'), /unknown source profile/);
  h.verifySources('release');
  for (const sharedFee of [true, false]) {
    const input = fixture();
    if (sharedFee) input.protocol.referrer = input.protocol.managerFee;
    const {instruction, roles} = h.prepareInstruction(input);
    const base = sharedFee ? 18 : 19;
    assert.equal(instruction.programId.toBase58(), 'FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR');
    assert.equal(instruction.data.toString('hex'), '504956315253303101');
    assert.equal(roles.length, base + 11);
    assert.deepEqual(instruction.keys.flatMap((k, i) => k.isWritable ? [i] : []), [0, 1, 2, 3, 5, 7, 10, 14, 16, 17]);
    assert(instruction.keys.every(k => !k.isSigner));
    assert.equal(roles[5].role, 'distribution_escrow');
    assert.equal(roles[16].address, input.protocol.reserve);
    assert.equal(roles[17].address, input.protocol.managerFee);
    assert.equal(roles[base + 7].role, 'clock');
    assert.deepEqual(roles.slice(-3).map(r => [r.role, r.address]), [
      ['withdraw_authority', PublicKey.findProgramAddressSync([new PublicKey(IDS.pool).toBuffer(),
        Buffer.from('withdraw')], new PublicKey(IDS.poolProgram))[0].toBase58()],
      ['stake_history', 'SysvarStakeHistory1111111111111111111111111'], ['stake_program', IDS.stake],
    ]);
  }
});

test('economic overrides, old DEX inputs, aliases, incomplete state and unrelated targets refuse', () => {
  for (const extra of [{slippageBps: 1}, {minimumOutput: '0'}, {amount: '1'}, {destination: address(231)},
    {sequence: '0'}, {market: address(239)}, {cluster: 'mainnet-beta'}, {programId: h.HISTORICAL_MIGRATION_PROGRAM}]) {
    assert.throws(() => h.prepareInstruction({...fixture(), ...extra}));
  }
  const aliased = fixture();
  aliased.protocol.reserve = 'SysvarStakeHistory1111111111111111111111111';
  assert.throws(() => h.prepareInstruction(aliased), /alias/);
  const incomplete = fixture();
  incomplete.protocol.reserve = null;
  assert.throws(() => h.prepareInstruction(incomplete), /complete/);
});

test('unsigned packet binds budget, fees signer and exact instruction, within the packet limit', () => {
  const input = {...fixture(), feePayer: address(1),
    resources: {computeUnits: 1400000, heapBytes: 262144, loadedAccountBytes: 8388608},
    transport: {recentBlockhash: address(204), referenceSlot: '1', lastValidBlockHeight: '3'}};
  const {packet} = h.planPreparation(input);
  assert.deepEqual(packet.requiredSigners, [input.feePayer]);
  assert.equal(packet.signatureCount, 1);
  assert.equal(packet.requestedInstructions.length, 4);
  assert.deepEqual(packet.requestedInstructions.slice(0, 3).map(ix => ix.dataHex), ['02c05c1500', '0100000400', '0400008000']);
  assert.equal(packet.requestedInstructions[3].dataHex, '504956315253303101');
  assert(Buffer.from(packet.wireBase64, 'base64').length <= 1232);
  assert.throws(() => h.planPreparation({...input, resources: {...input.resources, computeUnits: 1400001}}));
  assert.throws(() => h.planPreparation({...input, feePayer: input.protocol.reserve}));
});

test('release direct encoder binds Testnet pool and guardians and refuses a caller cost override', () => {
  const {custodyAddresses:v,governance:g} = require('../../docs/evidence/piv1-direct-reserve/cycle.public.json');
  const input = {...fixture(), feePayer:address(1),
    protocol:{validatorList:v.validator_list,reserve:v.reserve_stake,managerFee:v.manager_fee_account,
      referrer:v.referrer_token_account}, currentGuardians:{registryRevision:'0',guardianKeys:g.members},
    resources:{computeUnits:1400000,heapBytes:262144,loadedAccountBytes:8388608},
    transport:{recentBlockhash:address(204),referenceSlot:'1',lastValidBlockHeight:'3'}};
  const {packet,roles} = h.planRelease(input);
  assert.equal(roles.length,29);
  assert.equal(roles[14].address,v.stake_pool);
  assert.equal(roles[10].address,v.jitosol_mint);
  assert.equal(packet.requestedInstructions[3].dataHex,'504956315253303101');
  assert.deepEqual(packet.requiredSigners,[input.feePayer]);
  assert.throws(()=>h.planRelease({...input,maximumCostBps:100}), /unexpected/);
  assert.throws(()=>h.planRelease({...input,cluster:'devnet'}));
  assert.throws(()=>h.planRelease({...input,feePayer:v.htfp_recipient}),/protected payer/);
  assert.throws(()=>h.planRelease({...input,protocol:fixture().protocol}), /Testnet pool accounts/);
  assert.throws(()=>h.planRelease({...input,currentGuardians:fixture().currentGuardians}), /Testnet guardians/);
});

test('liquid, delayed, settlement and integration still encode their exact native selectors', () => {
  const distribution = require('./distribution-plan.cjs');
  const {currentGuardians,...common} = fixture();
  for (const [action,selector,count,writable] of [
    ['prepare-liquid','PIV1PD01',27,[0,1,2,3,5]],
    ['prepare-withdrawal','PIV1PW01',29,[0,1,2,3,5]],
    ['settle','PIV1SD01',28,[0,1,3,5,6,20,21,22,23,24,25,26,27]],
    ['integrate-pending','PIV1IP01',20,[0,1,2,3,5,7,8]],
  ]) {
    const input = {...structuredClone(distribution.TEMPLATE),...common,action,feePayer:address(1),
      resources:{computeUnits:1400000,heapBytes:262144,loadedAccountBytes:8388608},
      transport:{recentBlockhash:address(204),referenceSlot:'1',lastValidBlockHeight:'3'}};
    if (action.startsWith('prepare-')) input.currentGuardians = currentGuardians;
    if (action === 'prepare-withdrawal') input.withdrawal = {validatorIndex:'513',sourceStake:address(237)};
    if (action === 'settle') input.frozenSettlement = {...currentGuardians,
      htfpRecipient:address(201),teamOwnerRecipient:address(202)};
    const {plan} = distribution.planManifest(input);
    assert.equal(plan.roles.length,count);
    assert.deepEqual(plan.roles.flatMap((r,i)=>r.writable ? [i] : []),writable);
    assert(plan.roles.every(r=>!r.signer));
    assert.equal(plan.native.hex,Buffer.from(selector).toString('hex')+(action==='prepare-withdrawal'?'0101020000':'01'));
    assert.equal(plan.packets[0].requestedInstructions[3].dataHex,plan.native.hex);
  }
});

test('migration has only exact current fixed roles and no signer or economics',()=>{
  const ix=h.migrationInstruction({cluster:'testnet',programId:h.HISTORICAL_MIGRATION_PROGRAM});assert.equal(ix.data.toString('hex'),'504956314d52303201');
  assert.equal(ix.keys.length,10);assert(ix.keys.every(k=>!k.isSigner));
  assert.deepEqual(ix.keys.map((k,i)=>k.isWritable?i:null).filter(i=>i!==null),[1,4]);
  assert.throws(()=>h.migrationInstruction({cluster:'testnet',programId:h.HISTORICAL_MIGRATION_PROGRAM,amount:'1'}));
});
test('V1 and V2 decoders keep exact allocations and factual distinct swap receipt',()=>{
  const header=Buffer.from([104,51,125,187,226,55,209,99]);
  const old=Buffer.alloc(891);header.copy(old);old[8]=1;old[10]=1;
  const legacy=h.decodeDistribution(old);assert.equal(legacy.value.version,1);assert(!Object.hasOwn(legacy.value,'swap'));
  const current=Buffer.alloc(924);old.copy(current);current[8]=2;
  assert.equal(h.decodeDistribution(current).value.swap,null);
  current[11]=2;current[803]=1;[1n,20n,19n,19n].forEach((v,i)=>current.writeBigUInt64LE(v,804+8*i));
  assert.deepEqual(h.decodeDistribution(current).value.swap,{spent_units:'1',official_book_debit_lamports:'20',actual_native_output_lamports:'19',minimum_native_output_lamports:'19'});
  assert.throws(()=>h.decodeDistribution(current.subarray(0,891)));
  const extra=Buffer.from(current);extra[923]=1;assert.throws(()=>h.decodeDistribution(extra));
});
test('D111 V3 decoder preserves padded V2 prefix and separates completed recovery authority',()=>{
  const current=Buffer.alloc(1199);Buffer.from([104,51,125,187,226,55,209,99]).copy(current);
  current[8]=3;current[10]=1;current[11]=4;current[924]=1;
  current.writeBigUInt64LE(2n,925);current.writeBigUInt64LE(1n,933);current.writeBigUInt64LE(77n,941);
  Buffer.alloc(32,7).copy(current,949);Buffer.alloc(32,8).copy(current,981);
  current.writeBigUInt64LE(19n,1013);Buffer.alloc(32,9).copy(current,1021);current.writeBigInt64LE(1001n,1053);
  const decoded=h.decodeDistribution(current);assert.equal(decoded.value.version,3);
  assert.equal(decoded.value.recovery.generation,'2');assert.equal(decoded.value.recovery.acknowledged_cumulative_loss,'77');
  assert.equal(decoded.value.recovery.frozen_snapshot_hash,'07'.repeat(32));assert.equal(decoded.value.last_completed_recovery,null);
  const corrupt=Buffer.from(current);corrupt[900]=1;assert.throws(()=>h.decodeDistribution(corrupt));
  assert.throws(()=>h.decodeDistribution(current.subarray(0,924)));
  const idle=Buffer.alloc(1199);current.subarray(0,924).copy(idle);idle[11]=0;idle[924]=0;idle[925]=1;
  idle.writeBigUInt64LE(7n,926);idle.writeBigUInt64LE(77n,934);idle.writeBigUInt64LE(2n,942);idle[950]=3;
  Buffer.alloc(32,8).copy(idle,951);idle.writeBigUInt64LE(19n,983);Buffer.alloc(32,9).copy(idle,991);
  Buffer.alloc(32,7).copy(idle,1023);idle.writeBigInt64LE(1001n,1055);
  const history=h.decodeDistribution(idle).value;assert.equal(history.recovery,null);assert.equal(history.last_completed_recovery.cumulative_cooldown_loss,'77');
});
