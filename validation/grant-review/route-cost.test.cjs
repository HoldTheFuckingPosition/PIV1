'use strict';
const {test} = require('node:test');
const assert = require('node:assert/strict');
const {estimate,profiles,timing,fixture,report} = require('./route-cost.cjs');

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
  assert.equal(tiny.error,6077);
});

test('both compiled profiles distinguish an unavailable selector from quote refusal', () => {
  const {cases,launch} = report();
  assert.deepEqual(cases.map(row=>row.gate),['QUOTE_FITS','NO_POSITIVE_INPUT','NO_NATIVE_OUTPUT',
    'PROTOTYPE_COST_LIMIT','PROTOTYPE_COST_LIMIT','QUOTE_FITS','QUOTE_FITS','QUOTE_FITS','QUOTE_FITS']);
  for (const row of cases) {
    const direct = row.shortfall > 0n && row.shortfall < 1500000000n;
    assert.equal(row.route,direct ? 'PIV1RS01' : row.shortfall ? 'PIV1PW01' : 'PIV1PD01');
    assert.deepEqual(row.profiles.default,direct ? ['NO_COMPILED_ROUTE'] : []);
    if (row.route === 'PIV1PW01') {
      assert.equal(row.quote.escrowAtPreparation,row.pending);
      assert.equal(row.quote.projectedEscrow,row.outgoing);
    }
  }
  assert.equal(launch.ready,false);
  assert.equal(launch.m5,'NOT READY');
  assert(launch.unapproved.length);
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
  assert(profiles(replenished,{...open,reconciled:false}).december.includes('CUSTODY_RECONCILIATION_REQUIRED'));
  const delayed = fixture(1500000000n);
  delete delayed.pool.sourceCapacityLamports;
  assert.equal(estimate(delayed).gate,'SOURCE_CHECK_REQUIRED');
});

test('the 24-hour record timer never delays a feasible route or overrides ten days', () => {
  const prepared = 1000000n;
  const last = prepared+863999n;
  const quote = estimate(fixture(16839n));
  const gates = (now,row=quote) => profiles(row,{...open,...timing(now,prepared,last)}).december;
  assert.deepEqual(gates(last),['CADENCE_6038']);
  assert.deepEqual(gates(last+1n),[]);
  const delayed = fixture(1500000000n);
  delayed.minimumDelegation = 2000000000n;
  const insufficient = estimate(delayed);
  assert.deepEqual(gates(last+86399n,insufficient),['INSUFFICIENT_RETRY_6039','TARGET_BELOW_TECHNICAL_MINIMUM']);
  assert.deepEqual(gates(last+86400n,insufficient),['TARGET_BELOW_TECHNICAL_MINIMUM']);
  assert.equal(timing(0n,null,null).earliestPreparationUtc,null);
  assert.deepEqual(gates(last+86400n,estimate({...fixture(0n),hwm:150021918n})),['NO_YIELD']);
});

test('u64 bounds and exact provisional 15 bps comparison', () => {
  const s = fixture(1400000000n);
  s.pool.solFee = {numerator:15n,denominator:10000n};
  assert.equal(estimate(s).gate,'QUOTE_FITS');
  s.pool.solFee.numerator++;
  assert.equal(estimate(s).gate,'PROTOTYPE_COST_LIMIT');
  assert.throws(()=>estimate({...s,pending:-1n}),/u64/);
  assert.throws(()=>estimate({...s,queue:(1n<<64n)-1n}),/u64/);
  assert.throws(()=>estimate({...s,pool:{...s.pool,mint:0n}}),/invalid supply/);
});
