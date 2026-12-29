'use strict';
const {test} = require('node:test');
const assert = require('node:assert/strict');
const {estimate,profiles,nextAction,timing,fixture,report} = require('./route-cost.cjs');

const open = {idle:true,paused:false,reconciled:true,cadenceElapsed:true,insufficientCooldownElapsed:true};
test('December reference ratio uses the whole position and ceiling pool fee', () => {
  const full = estimate(fixture(16839n));
  assert.deepEqual([full.gross,full.outgoing,full.pending,full.prior],[20920n,16839n,0n,0n]);
  const {spent,debit,feeUnits,output,feeBook,rounding,cost,residual,proposedHwm,postCpiResidual} = full.quote;
  assert.deepEqual([spent,debit,feeUnits,output,feeBook,rounding,cost],[12549n,16839n,13n,16821n,17n,1n,18n]);
  assert.equal(residual,proposedHwm);
  assert(postCpiResidual >= proposedHwm);
  const tiny = estimate(fixture(1000n));
  const q = tiny.quote;
  assert.deepEqual([q.spent,q.debit,q.output,q.cost,q.costBpsCeiling],[745n,1000n,998n,2n,20n]);
  assert.equal(tiny.gate,'QUOTE_FITS');
  assert.equal(estimate(fixture(1000n),'december').error,6077);
});

test('release and historical profiles distinguish unavailable selectors from cost refusals', () => {
  const {cases,launch} = report();
  assert.deepEqual(cases.map(row=>row.gate),['QUOTE_FITS','NO_POSITIVE_INPUT','NO_NATIVE_OUTPUT',
    'TOTAL_COST_LIMIT','TOTAL_COST_LIMIT','QUOTE_FITS','TOTAL_COST_LIMIT','QUOTE_FITS',
    'QUOTE_FITS','QUOTE_FITS','QUOTE_FITS','QUOTE_FITS']);
  for (const row of cases) {
    const direct = row.shortfall > 0n && row.shortfall < 1500000000n;
    assert.equal(row.route,direct ? 'PIV1RS01' : row.shortfall ? 'PIV1PW01' : 'PIV1PD01');
    assert.deepEqual(row.profiles.historicalDefault,direct ? ['NO_COMPILED_ROUTE'] : []);
    assert.deepEqual(row.profiles.release,row.gate === 'QUOTE_FITS' ? [] : [row.gate]);
    assert.deepEqual(row.profiles.december,[200n,1000n].includes(row.shortfall) ? ['TOTAL_COST_LIMIT'] : row.profiles.release);
    if (row.route === 'PIV1PW01') {
      assert.equal(row.quote.escrowAtPreparation,row.pending);
      assert.equal(row.quote.projectedEscrow,row.outgoing);
    }
  }
  assert.equal(launch.ready,false);
  assert.equal(launch.m5,'RETIRED_BY_FOUNDER_NOT_PASSED');
  assert(launch.open.length);
});

test('one additional pending lamport removes the gap without a reserve debit', () => {
  const state = fixture(1n);
  assert.equal(state.pending,16838n);
  assert.equal(estimate(state).error,6074);
  state.pending += 1n;
  const liquid = estimate(state);
  assert.equal(liquid.route,'PIV1PD01');
  assert.equal(liquid.quote.spent,0n);
  assert.equal(liquid.pendingUsed,16839n);
  assert.equal(estimate(fixture(0n)).pending,1000000000n);
});

test('reserve liquidity, freshness, custody and delayed source gates fail closed', () => {
  const {missing,stale,liquidity,replenished,rent} = report().controls;
  assert.deepEqual([missing.gate,stale.error,liquidity.error,replenished.gate,rent.error],
    ['MISSING_POOL',6046,6076,'QUOTE_FITS',6020]);
  const restricted = fixture(1n);
  restricted.pool.restricted = true;
  assert.equal(estimate(restricted).error,6018);
  assert(profiles(fixture(16839n),{...open,reconciled:false}).gates.release.includes('CUSTODY_RECONCILIATION_REQUIRED'));
  assert.equal(nextAction([stale.gate]),'REFRESH_CURRENT_EPOCH_POOL');
  assert.equal(nextAction([liquidity.gate]),'RECHECK_AFTER_RESERVE_REPLENISHMENT');
  assert.equal(nextAction([]),'REVIEW_FRESH_QUOTE');
  const delayed = fixture(1500000000n);
  delete delayed.pool.sourceCapacityLamports;
  assert.equal(estimate(delayed).gate,'SOURCE_CHECK_REQUIRED');
});

test('the 24-hour record timer never delays a feasible route or overrides ten days', () => {
  const prepared = 1000000n;
  const last = prepared+863999n;
  const gates = (now,state=fixture(16839n)) => profiles(state,{...open,...timing(now,prepared,last)}).gates.release;
  assert.deepEqual(gates(last),['CADENCE_6038']);
  assert.deepEqual(gates(last+1n),[]);
  const delayed = fixture(1500000000n);
  delayed.minimumDelegation = 2000000000n;
  assert.deepEqual(gates(last+86399n,delayed),['INSUFFICIENT_RETRY_6039','TARGET_BELOW_TECHNICAL_MINIMUM']);
  assert.deepEqual(gates(last+86400n,delayed),['TARGET_BELOW_TECHNICAL_MINIMUM']);
  assert.equal(timing(0n,null,null).earliestPreparationUtc,null);
  assert.deepEqual(gates(last+86400n,{...fixture(0n),hwm:150021918n}),['NO_YIELD']);
});

test('new direct cost ceiling includes exactly 1% at the 29 December ratio', () => {
  const state = fixture(1000n);
  state.units = 857021666n;
  state.hwm = 1150005289n;
  Object.assign(state.pool,{total:4476707693494n,supply:3336172141495n,mint:3336172141495n});
  for (const [gap,cost,gate] of [[199n,2n,'TOTAL_COST_LIMIT'],[200n,2n,'QUOTE_FITS'],
    [210n,3n,'TOTAL_COST_LIMIT'],[1000n,2n,'QUOTE_FITS'],[4796n,6n,'QUOTE_FITS']]) {
    state.pending = 4796n-gap;
    const row = estimate(state);
    assert.deepEqual([row.shortfall,row.quote.debit,row.quote.cost,row.gate],[gap,gap,cost,gate]);
    assert.equal(row.quote.output,gap-cost);
    assert.equal(row.quote.poolFeeWithinLimit,true);
    assert.equal(row.quote.totalCostWithinLimit,gate === 'QUOTE_FITS');
    assert.equal(estimate(state,'december').gate,gap === 4796n ? 'QUOTE_FITS' : 'TOTAL_COST_LIMIT');
  }
  assert.deepEqual(profiles(null,{...open,idle:false}).distribution,{gate:'ACTIVE_ROUND'});
});

test('both nominal limits use wide products, support SPL zero fees and reject malformed fees', () => {
  const s = fixture(1400000000n);
  for (const [profile,bps] of [['december',15n],['release',100n]]) {
    const scale = 10n**15n;
    s.pool.solFee = {numerator:bps*scale,denominator:10000n*scale};
    const exact = estimate(s,profile);
    assert.equal(exact.gate,'QUOTE_FITS');
    assert.equal(exact.quote.costBpsCeiling,bps);
    s.pool.solFee.numerator++;
    assert.equal(estimate(s,profile).gate,'POOL_FEE_LIMIT');
  }
  for (const denominator of [0n,1n,(1n<<64n)-1n]) {
    s.pool.solFee = {numerator:0n,denominator};
    assert.equal(estimate(s).quote.cost,0n);
  }
  for (const denominator of [0n,1n]) {
    s.pool.solFee = {numerator:2n,denominator};
    assert.throws(()=>estimate(s),/invalid withdrawal fee/);
  }
  const liquid = fixture(0n);
  liquid.pool.solFee = {numerator:1n,denominator:0n};
  assert.throws(()=>estimate(liquid),/invalid withdrawal fee/);
  assert.throws(()=>estimate(s,101),/unknown direct cost profile/);
  s.pool.solFee = {numerator:0n,denominator:0n};
  assert.throws(()=>estimate({...s,pending:-1n}),/u64/);
  assert.throws(()=>estimate({...s,queue:(1n<<64n)-1n}),/u64/);
  assert.throws(()=>estimate({...s,pool:{...s.pool,mint:0n}}),/invalid supply/);
});
