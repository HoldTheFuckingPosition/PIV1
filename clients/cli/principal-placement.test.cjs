'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const {PROGRAM} = require('./hybrid-instructions.cjs');
const {PublicKey, IDS} = require('./initializer-plan.cjs');
const {quotePlacement, planPlacement, encodeRequest, decodePlacementEvent} = require('./principal-placement.cjs');
const address = n => new PublicKey(Buffer.alloc(32, n)).toBase58();
const max = (1n << 64n) - 1n;
const state = {
  poolTotalLamports: '4475658794555', poolTokenSupply: '3335425462948', mintSupply: '3335425462948',
  pendingSolLamports: '0', pendingJitosolUnits: '0', historicalSolLamports: '1000000000',
  historicalJitosolUnits: '0', hwmLamports: '1000000000', paused: false, lifecycle: 'Idle',
  currentEpoch: '1', lastUpdateEpoch: '1', solDepositAuthority: null, solDepositFeeNumerator: '0',
  configuredSlippageBps: 1,
};
const request = {selector: 'PIV1SP02', depositLamports: '1000000000', minimumPoolTokensOut: '745236760',
  maximumSponsorLamports: '2'};
const manifest = {
  cluster: 'testnet', programId: PROGRAM, feePayer: address(1), sponsor: address(1), request, state,
  protocol: {validatorList: address(231), reserve: address(232), managerFee: address(233), referrer: address(234)},
  protectedRoles: {guardianKeys: [101, 102, 103, 104, 105, 106].map(address), htfpRecipient: address(107),
    teamOwnerRecipient: address(108)},
  resources: {computeUnits: 1400000, heapBytes: 262144, loadedAccountBytes: 8388608},
  transport: {recentBlockhash: address(204), lastValidBlockHeight: '2', referenceSlot: '1'},
};

test('shared Rust fixtures agree with the exact fractional loss in arbitrary precision', () => {
  const csv = fs.readFileSync(require.resolve('./rounding-vectors.csv'), 'utf8').trim().split('\n');
  assert.equal(csv.shift(), 'T,S,Q,H,A,m,before,raw,D,H_next,Q_next,after');
  assert.equal(csv.length, 26);
  for (const row of csv) {
    const [T, S, Q, H, A, m, before, raw, D, nextH, nextQ, after] = row.split(',').map(BigInt);
    assert.equal(m, A * S / T);
    // Exact real loss L, less the pre-deposit fractional token book value.
    // Taking ceil(L - frac(QT/S)) gives the difference between the two floors.
    const numerator = (A * S - m * T) * (S - Q) - (Q * T % S) * (S + m);
    const denominator = S * (S + m);
    assert.equal(D, (numerator + denominator - 1n) / denominator);
    const q = quotePlacement({...request, depositLamports: String(A), minimumPoolTokensOut: '0',
      maximumSponsorLamports: String(D)}, {...state, poolTotalLamports: String(T), poolTokenSupply: String(S),
      mintSupply: String(S), historicalSolLamports: String(H), historicalJitosolUnits: String(Q),
      hwmLamports: String(before)});
    assert.equal(q.status, 'QUOTED');
    assert.deepEqual([q.mintedUnits, q.beforeLamports, q.rawLamports, q.correctionLamports,
      q.nextQueueLamports, q.nextJitosolUnits, q.afterLamports].map(BigInt), [m, before, raw, D, nextH, nextQ, after]);
  }
});

test('one signature may fund the fee and exact correction, with either manager layout', () => {
  for (const shared of [false, true]) for (const sponsor of [address(1), address(3)]) {
    const input = structuredClone(manifest);
    input.sponsor = sponsor;
    if (shared) input.protocol.referrer = input.protocol.managerFee;
    const {roles, packet, quote} = planPlacement(input);
    assert.equal(quote.correctionLamports, '2');
    assert.equal(quote.contributionLamports, '0');
    assert.equal(quote.afterLamports, state.hwmLamports);
    assert.equal(roles.length, shared ? 21 : 22);
    assert.deepEqual(roles.slice(-3).map(r => r.role), ['withdraw_authority', 'guardian_registry', 'sponsor']);
    assert.equal(roles.at(-3).address, PublicKey.findProgramAddressSync(
      [new PublicKey(IDS.pool).toBuffer(), Buffer.from('withdraw')], new PublicKey(IDS.poolProgram))[0].toBase58());
    const ix = packet.wireInstructions.at(-1);
    assert.equal(ix.programId, PROGRAM);
    assert.equal(ix.dataHex, '50495631535030320100ca9a3b0000000018696b2c000000000200000000000000');
    assert.deepEqual(ix.accounts.filter(a => a.signer).map(a => a.address), [sponsor]);
    assert.deepEqual(ix.accounts.flatMap((a, i) => a.writable ? [i] : []),
      [0, 3, 7, 10, 14, 16, 17, ...(shared ? [] : [18]), roles.length - 1]);
    assert.equal(packet.signatureCount, sponsor === input.feePayer ? 1 : 2);
    assert.equal(packet.wireBytes, (shared ? 919 : 952) + (packet.signatureCount === 1 ? 0 : 96));
  }
});

test('strict encoding, explicit caps and amounts, unchanged holdings use the whole book', () => {
  const {sponsor, protectedRoles, ...strict} = manifest;
  strict.request = {selector: 'PIV1SP01', depositLamports: '1000000000', minimumPoolTokensOut: '745236760'};
  assert.equal(encodeRequest(strict.request).toString('hex'), '50495631535030310100ca9a3b0000000018696b2c00000000');
  const required = planPlacement(strict);
  assert.equal(required.quote.status, 'SPONSOR_REQUIRED');
  assert.equal(required.packet, null);
  const old = {...state, historicalJitosolUnits: '111801254', pendingJitosolUnits: '100',
    pendingSolLamports: '321', mintSupply: '3335425462944'};
  const one = quotePlacement(request, old);
  assert.equal(one.correctionLamports, '1');
  const smaller = {...strict.request, depositLamports: '999999999'};
  const free = planPlacement({...strict, request: smaller, state: old});
  assert.equal(free.quote.mintedUnits, one.mintedUnits);
  assert.equal(free.quote.correctionLamports, '0');
  assert.equal(free.roles.length, 20);
  assert(free.roles.every(r => !r.signer));
  assert.equal(free.packet.wireInstructions.at(-1).dataHex, encodeRequest(smaller).toString('hex'));
  assert.equal(quotePlacement({...request, depositLamports: smaller.depositLamports,
    maximumSponsorLamports: '0'}, old).status, 'QUOTED');
  for (const cap of ['0', '1', String(max)]) {
    const plan = planPlacement({...manifest, request: {...request, maximumSponsorLamports: cap}});
    assert.equal(plan.quote.correctionLamports, '2');
    assert.equal(plan.quote.status, cap === String(max) ? 'QUOTED' : 'CAP_TOO_LOW');
    assert.equal(plan.packet === null, cap !== String(max));
  }
  assert.equal(quotePlacement({...request, minimumPoolTokensOut: '745236761'}, state).status, 'MINIMUM_NOT_MET');
  assert.equal(quotePlacement({...request, minimumPoolTokensOut: '0'}, state).protectedMinimumUnits, '745162236');
  const empty = {...state, poolTotalLamports: '0', poolTokenSupply: '0', mintSupply: '0'};
  assert.equal(quotePlacement(strict.request, empty).correctionLamports, '0');
  assert.throws(() => quotePlacement(request, empty));
});

test('atomic startup only quotes the recognized amount and waits for productive placement', () => {
  const input = structuredClone(manifest);
  input.request.selector = 'PIV1IB02';
  Object.assign(input.state, {historicalSolLamports: '0', hwmLamports: '0', pendingSolLamports: '1000000000'});
  const plan = planPlacement(input);
  assert.equal(plan.quote.contributionLamports, '1000000000');
  assert.equal(plan.quote.nextQueueLamports, '2');
  assert(plan.roles[2].writable && plan.roles[8].writable);
  assert.equal(plan.packet.wireInstructions.at(-1).dataHex, '50495631494230320100ca9a3b0000000018696b2c000000000200000000000000');
  assert.throws(() => quotePlacement({...input.request, depositLamports: '999999999'}, input.state));
  const {sponsor, protectedRoles, ...legacy} = input;
  legacy.request = {selector: 'PIV1IB01'};
  assert.equal(planPlacement(legacy).packet, null);
  input.state.pendingJitosolUnits = '111801254';
  assert.equal(planPlacement(input).quote.contributionLamports, '1150021120');
  input.state.pendingSolLamports = '0';
  const tokens = planPlacement(legacy);
  assert.equal(tokens.quote.contributionLamports, '150021120');
  assert.equal(tokens.packet.wireInstructions.at(-1).dataHex, '504956314942303101');
  assert.equal(quotePlacement(legacy.request, {...input.state, poolTotalLamports: '1'}).status, 'PLACE_OR_ACCUMULATE');
  for (const total of ['4475658794555', '2000000000000']) {
    const tiny = quotePlacement({...request, depositLamports: '1', minimumPoolTokensOut: '0'},
      {...state, poolTotalLamports: total});
    assert.equal(tiny.status, 'ACCUMULATE');
  }
});

test('no implicit caps, noncanonical quantities, aliases, stale pool, deficits or overflow', () => {
  for (const cap of [undefined, null, 2, '02', ' 2', '-1', String(max + 1n)]) {
    assert.throws(() => encodeRequest({...request, maximumSponsorLamports: cap}));
  }
  for (const bad of [{selector: 'PIV1SP01'}, {selector: 'PIV1IB01'}, {selector: 'PIV1SP03'},
    {depositLamports: '0'}, {slippageBps: 2}]) assert.throws(() => encodeRequest({...request, ...bad}));
  for (const bad of [{poolTotalLamports: 9756406519054302}, {mintSupply: '3335425462949'},
    {mintSupply: '0', pendingJitosolUnits: '1'}, {lifecycle: 'Settled'}, {paused: true}, {currentEpoch: '2'},
    {solDepositAuthority: address(7)}, {solDepositFeeNumerator: '1'}, {configuredSlippageBps: 2},
    {hwmLamports: '1000000001'}, {poolTotalLamports: String(max)}, {poolTokenSupply: String(max)}]) {
    assert.throws(() => quotePlacement(request, {...state, ...bad}));
  }
  for (const bad of [{programId: address(55)}, {cluster: 'mainnet-beta'}, {sponsor: undefined},
    {sponsor: address(2)}, {sponsor: address(101)}, {sponsor: address(108)}, {sponsor: address(231)},
    {sponsor: IDS.token}, {feePayer: address(232)}, {protocol: {...manifest.protocol, reserve: address(231)}}]) {
    assert.throws(() => planPlacement({...manifest, ...bad}));
  }
});

test('event decoder keeps u64 precision and refuses unknown tags or wrong lengths', () => {
  const config = Buffer.alloc(32, 4), sponsor = Buffer.alloc(32, 3);
  const fields = Buffer.alloc(48);
  [1000000000n, 745236760n, max, 2n, 1000000000n, 1000000000n]
    .forEach((value, i) => fields.writeBigUInt64LE(value, 8 * i));
  const data = Buffer.concat([Buffer.from('1930f0e1ebcd5237', 'hex'), config, sponsor, fields]);
  assert.deepEqual(decodePlacementEvent(data), {name: 'SponsoredSolStaked', config: address(4), sponsor: address(3),
    deposited_sol_lamports: '1000000000', minted_jitosol_units: '745236760', maximum_sponsor_lamports: String(max),
    correction_lamports: '2', historical_value_before_lamports: '1000000000', historical_value_after_lamports: '1000000000'});
  assert.equal(decodePlacementEvent(Buffer.concat([Buffer.from('922e26d7fe7fb40e', 'hex'), config,
    Buffer.alloc(32)])).name, 'PendingSolStaked');
  assert.equal(decodePlacementEvent(Buffer.concat([Buffer.from('3fa7052e3339c474', 'hex'), config,
    Buffer.alloc(24)])).name, 'InitialContributionsBootstrapped');
  for (const bad of [Buffer.alloc(120), data.subarray(0, 119), Buffer.concat([data, Buffer.alloc(1)])]) {
    assert.throws(() => decodePlacementEvent(bad));
  }
});
