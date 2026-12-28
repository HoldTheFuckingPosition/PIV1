'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const {PublicKey, IDS, SCHEMA} = require('./initializer-plan.cjs');
const {PROGRAM, HISTORICAL_MIGRATION_PROGRAM} = require('./hybrid-instructions.cjs');
const {planFreshGenesis, decodeFreshRound} = require('./fresh-genesis.cjs');

const address = n => new PublicKey(Buffer.alloc(32, n)).toBase58();
const signers = [1, 3, 6, 9, 10, 11].map(address);
const createKey = address(80);
const [multisig] = PublicKey.findProgramAddressSync(
  [Buffer.from('multisig'), Buffer.from('multisig'), new PublicKey(createKey).toBuffer()], new PublicKey(IDS.squads));
const manifest = {schema: SCHEMA, cluster: 'testnet', programId: address(217), feePayer: address(16), rentPayer: address(16),
  governance: {multisigAddress: multisig.toBase58(), createKey, vaultIndex: 0, bufferIndex: 0,
    transactionIndex: '1', currentTransactionIndex: '0', staleTransactionIndex: '0', guardians: signers,
    guardianSlotPermutation: [5, 4, 3, 2, 1, 0], creator: signers[0], executor: signers[0],
    approvers: signers.slice(0, 4), timeLockSeconds: 0},
  protocol: {validatorList: address(231), reserve: address(232), managerFee: address(233), referrer: address(234)},
  recipients: {htfpRecipient: address(107), teamOwnerRecipient: address(108)},
  initialization: {initiallyPaused: false, anchorUnixTimestamp: '0'},
  transport: {recentBlockhash: address(204), lastValidBlockHeight: '2', referenceSlot: '1',
    altAuthority: address(16), altRecentSlot: '1'}};

test('fresh local Squads plan sizes V2 and V3 and uses supplied rent minima', () => {
  const sizes = [1014, 1199, 210, 84, 84, 84, 84, 84, 84, 0, 0, 0, 0, 0, 165, 165];
  const rent = Object.fromEntries(sizes.map(n => [n, String((128 + n) * 6960)]));
  const result = planFreshGenesis(manifest, rent);
  assert.equal(result.configVersion, 2);
  assert.equal(result.distributionVersion, 3);
  assert.deepEqual(result.plan.accountSizes.pivTargets, sizes);
  assert.equal(BigInt(result.grossTargetRentLamports), sizes.reduce((n, size) => n + BigInt(rent[size]), 0n));
  assert.equal(BigInt(result.targetRentLamports[1]) - (128n + 891n) * 6960n, 2143680n);
  assert.equal(result.plan.native.bytes, 313);
  assert.equal(Buffer.from(result.plan.native.hex, 'hex').subarray(0, 9).toString('hex'), '50495631494e303202');
  assert.equal(result.plan.packets.filter(p => p.name.startsWith('approve_')).length, 4);
  assert(result.plan.packets.every(p => p.wireBytes <= 1232));
  assert.throws(() => planFreshGenesis(manifest, {...rent, 1199: undefined}));
  for (const programId of [PROGRAM, HISTORICAL_MIGRATION_PROGRAM]) {
    assert.throws(() => planFreshGenesis({...manifest, programId}, rent), /existing Testnet installation/);
  }
});

test('fresh V3 readback rejects nonempty state, wrong bump, stale size and bad padding', () => {
  const [, bump] = PublicKey.findProgramAddressSync([Buffer.from('distribution')], new PublicKey(manifest.programId));
  const bytes = Buffer.alloc(1199);
  bytes.set([104, 51, 125, 187, 226, 55, 209, 99, 3, bump, 1]);
  const {value} = decodeFreshRound(manifest.programId, bytes);
  assert.equal(value.lifecycle, 'Idle');
  assert.equal(value.active_sequence, '0');
  for (const field of ['last_completed', 'swap', 'recovery', 'last_completed_recovery']) assert.equal(value[field], null);
  for (const offset of [8, 9, 10, 11, 14, 22, 803, 900, 924, 925, 1198]) {
    const corrupt = Buffer.from(bytes);
    corrupt[offset] ^= 1;
    assert.throws(() => decodeFreshRound(manifest.programId, corrupt));
  }
  for (const size of [891, 924]) assert.throws(() => decodeFreshRound(manifest.programId, bytes.subarray(0, size)));
});
