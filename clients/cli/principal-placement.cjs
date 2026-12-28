'use strict';

// Candidate only. Arithmetic uses supplied observations. The program authenticates
// the pool, custody, governance roles, epoch, signer and final CPI receipts.
const assert = require('node:assert/strict');
const {createHash} = require('node:crypto');
const {PROGRAM} = require('./hybrid-instructions.cjs');
const {IDS, PublicKey, packet} = require('./initializer-plan.cjs');
const intake = require('../../validation/rent-v2-client/intake-plan-v2.cjs');
const {TransactionInstruction} = require(require('../../validation/genesis-transport/transport.cjs').SDK);
const U64 = (1n << 64n) - 1n;
const sponsored = s => s === 'PIV1SP02' || s === 'PIV1IB02';

function fields(obj, names) {
  assert.deepEqual(Object.keys(obj).sort(), [...names].sort(), 'missing or unexpected fields');
}
function checked(n) {
  assert(n >= 0n && n <= U64, 'u64 out of range');
  return n;
}
function amount(value) {
  assert(typeof value === 'string' && /^(0|[1-9][0-9]{0,19})$/.test(value), 'expected decimal string');
  return checked(BigInt(value));
}

function encodeRequest(request) {
  const {selector} = request;
  const place = selector !== 'PIV1IB01';
  assert(!place || selector === 'PIV1SP01' || sponsored(selector), 'unsupported selector');
  fields(request, ['selector', ...(place ? ['depositLamports', 'minimumPoolTokensOut'] : []),
    ...(sponsored(selector) ? ['maximumSponsorLamports'] : [])]);
  const data = Buffer.alloc(!place ? 9 : sponsored(selector) ? 33 : 25);
  data.write(selector);
  data[8] = 1;
  if (place) {
    const deposit = amount(request.depositLamports);
    assert(deposit > 0n, 'zero placement');
    data.writeBigUInt64LE(deposit, 9);
    data.writeBigUInt64LE(amount(request.minimumPoolTokensOut), 17);
    if (sponsored(selector)) data.writeBigUInt64LE(amount(request.maximumSponsorLamports), 25);
  }
  return data;
}

// Keep unrecognized assets out of H and Q. Only an initial integration can
// recognize pending holdings in this instruction. Deposit fees and network fees
// cannot be paid from D. There is deliberately no default sponsor amount.
function quotePlacement(request, state) {
  encodeRequest(request);
  const {selector} = request;
  const initial = selector === 'PIV1IB01' || selector === 'PIV1IB02';
  const T = amount(state.poolTotalLamports), S = amount(state.poolTokenSupply);
  const actual = amount(state.mintSupply);
  const pendingSol = amount(state.pendingSolLamports), pendingUnits = amount(state.pendingJitosolUnits);
  const historicalSol = amount(state.historicalSolLamports), historicalUnits = amount(state.historicalJitosolUnits);
  const hwm = amount(state.hwmLamports);
  assert(state.paused === false && state.lifecycle === 'Idle', 'unpaused Idle required');
  assert.equal(amount(state.lastUpdateEpoch), amount(state.currentEpoch), 'stale pool');
  assert(historicalUnits + pendingUnits <= actual && actual <= S, 'invalid supply');
  const empty = T === 0n && S === 0n;
  assert((T > 0n && S > 0n) || (empty && selector === 'PIV1SP01'), 'invalid pool');
  if (initial) assert(historicalSol === 0n && historicalUnits === 0n && hwm === 0n, 'existing history');
  const H = initial ? pendingSol : historicalSol, Q = initial ? pendingUnits : historicalUnits;
  const oldTokens = empty ? 0n : Q * T / S;
  const before = checked(H + oldTokens);
  assert(before >= hwm, 'existing HWM deficit');
  if (selector === 'PIV1IB01') {
    return oldTokens === 0n ? {status: 'PLACE_OR_ACCUMULATE'} :
      {status: 'QUOTED', contributionLamports: String(before)};
  }
  assert(state.solDepositAuthority === null && amount(state.solDepositFeeNumerator) === 0n,
    'permissionless zero-fee pool required');
  assert([0, 1].includes(state.configuredSlippageBps), 'unsupported slippage');
  const A = amount(request.depositLamports);
  assert(initial ? A === H : A <= H, 'queue mismatch');
  const m = checked(empty ? A : A * S / T);
  if (!m) return {status: 'ACCUMULATE', mintedUnits: '0'};
  const total = checked(T + A), supply = checked(S + m);
  const newTokens = checked((Q + m) * total / supply);
  const raw = checked(H - A + newTokens);
  const D = checked(before - raw);
  assert(D <= (empty ? 0n : (T + S - 1n) / S), 'rounding bound exceeded');
  if (D >= A) return {status: 'ACCUMULATE', mintedUnits: String(m), correctionLamports: String(D)};
  const queue = checked(H - A + D), after = checked(queue + newTokens);
  assert.equal(after, before);
  const caller = amount(request.minimumPoolTokensOut);
  const floor = m * (10000n - BigInt(state.configuredSlippageBps)) / 10000n;
  const minimum = caller > floor ? caller : floor;
  let status = 'QUOTED';
  if (minimum > m) status = 'MINIMUM_NOT_MET';
  else if (sponsored(selector)) {
    if (D > amount(request.maximumSponsorLamports)) status = 'CAP_TOO_LOW';
  } else if (D > 0n) status = 'SPONSOR_REQUIRED';
  return {status, depositLamports: String(A), mintedUnits: String(m), protectedMinimumUnits: String(minimum),
    beforeLamports: String(before), rawLamports: String(raw), correctionLamports: String(D),
    nextQueueLamports: String(queue), nextJitosolUnits: String(Q + m), afterLamports: String(after),
    contributionLamports: initial ? String(before) : '0'};
}

function planPlacement(input) {
  const {programId, cluster, feePayer, protocol, resources, transport, request, state, sponsor, protectedRoles} = input;
  const hasSponsor = sponsored(request.selector);
  fields(input, ['programId', 'cluster', 'feePayer', 'protocol', 'resources', 'transport', 'request', 'state',
    ...(hasSponsor ? ['sponsor', 'protectedRoles'] : [])]);
  assert.equal(cluster, 'testnet');
  assert.equal(programId, PROGRAM);
  // All four selectors share the complete IB01 account prefix and transport.
  const {manifest, missing} = intake.validateManifest({...intake.TEMPLATE, cluster, programId, feePayer,
    action: 'bootstrap-initial', bootstrap: protocol, resources, transport});
  assert.deepEqual(missing, [], 'incomplete manifest');
  const d = intake.derived(programId);
  const {roles} = intake.actionInstruction(manifest, d);
  if (request.selector !== 'PIV1IB01') {
    const writable = new Set(['config', 'principal_sol', 'principal_token', 'mint', 'pool', 'reserve',
      'manager_fee', 'referrer']);
    if (request.selector === 'PIV1IB02') {
      writable.add('pending_sol');
      writable.add('pending_token');
    }
    for (const role of roles) role.writable = writable.has(role.role);
    const [withdraw] = PublicKey.findProgramAddressSync(
      [new PublicKey(IDS.pool).toBuffer(), Buffer.from('withdraw')], new PublicKey(IDS.poolProgram));
    roles.push({role: 'withdraw_authority', address: withdraw.toBase58(), writable: false, signer: false});
  }
  assert(!roles.some(r => r.address === feePayer), 'fee payer alias');
  if (hasSponsor) {
    fields(protectedRoles, ['guardianKeys', 'htfpRecipient', 'teamOwnerRecipient']);
    const {guardianKeys, htfpRecipient, teamOwnerRecipient} = protectedRoles;
    assert(Array.isArray(guardianKeys) && guardianKeys.length === 6 && new Set(guardianKeys).size === 6);
    const protectedKeys = [...guardianKeys, htfpRecipient, teamOwnerRecipient];
    for (const address of [...protectedKeys, sponsor]) assert.equal(new PublicKey(address).toBase58(), address);
    assert(PublicKey.isOnCurve(new PublicKey(sponsor).toBytes()), 'invalid sponsor signer');
    assert(![programId, ...Object.values(IDS), ...protectedKeys].includes(sponsor), 'protected sponsor alias');
    roles.push({role: 'guardian_registry', address: d.guardian_registry, writable: false, signer: false},
      {role: 'sponsor', address: sponsor, writable: true, signer: true});
  }
  assert.equal(new Set(roles.map(r => r.address)).size, roles.length, 'account alias');
  const quote = quotePlacement(request, state);
  if (quote.status !== 'QUOTED') return {quote, packet: null};
  const ix = new TransactionInstruction({programId: new PublicKey(programId), data: encodeRequest(request),
    keys: roles.map(r => ({pubkey: new PublicKey(r.address), isSigner: r.signer, isWritable: r.writable}))});
  const unsigned = packet({m: manifest}, request.selector, [...intake.budgets(resources), ix]);
  assert.deepEqual(unsigned.requiredSigners, hasSponsor && feePayer !== sponsor ? [feePayer, sponsor] : [feePayer]);
  return {status: 'OFFLINE_PLAN_ONLY', quote, roles, packet: unsigned};
}

// Decode the Anchor event payload after verifying the emitting program and
// transaction success separately. A log alone cannot prove commitment.
function decodePlacementEvent(bytes) {
  assert(Buffer.isBuffer(bytes));
  for (const [name, names] of [
    ['PendingSolStaked', ['deposited_sol_lamports', 'minted_jitosol_units',
      'historical_value_before_lamports', 'historical_value_after_lamports']],
    ['SponsoredSolStaked', ['deposited_sol_lamports', 'minted_jitosol_units',
      'maximum_sponsor_lamports', 'correction_lamports',
      'historical_value_before_lamports', 'historical_value_after_lamports']],
    ['InitialContributionsBootstrapped', ['integrated_sol_lamports', 'integrated_jitosol_units', 'contribution_value_lamports']],
  ]) {
    const discriminator = createHash('sha256').update('event:' + name).digest().subarray(0, 8);
    if (!bytes.subarray(0, 8).equals(discriminator)) continue;
    const start = name === 'SponsoredSolStaked' ? 72 : 40;
    assert.equal(bytes.length, start + names.length * 8, 'wrong event length');
    const event = {name, config: new PublicKey(bytes.subarray(8, 40)).toBase58()};
    if (start === 72) event.sponsor = new PublicKey(bytes.subarray(40, 72)).toBase58();
    names.forEach((field, i) => { event[field] = String(bytes.readBigUInt64LE(start + 8 * i)); });
    return event;
  }
  throw new Error('unknown event discriminator');
}

module.exports = {encodeRequest, quotePlacement, planPlacement, decodePlacementEvent};
