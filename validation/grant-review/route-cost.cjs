'use strict';
// V3 preparation only. Integer projections are not receipts or an execution client.
const assert = require('node:assert/strict');
const LIMIT = 1_500_000_000n;
const DIRECT_BPS = Object.freeze({december:15n,release:100n});
const U64 = (1n << 64n) - 1n;
const min = (a,b) => a < b ? a : b;
const positive = n => n > 0n ? n : 0n;
const ceil = (a,b) => (a+b-1n)/b;
const json = value => JSON.stringify(value, (_,v) => typeof v === 'bigint' ? String(v) : v, 2);
const utc = seconds => seconds === null ? null : new Date(Number(seconds)*1000).toISOString();
function checked(n) {
  assert(typeof n === 'bigint' && n >= 0n && n <= U64, 'u64 required');
  return n;
}
function timing(now, prepared, insufficient) {
  const next = prepared === null ? null : prepared + 864000n;
  const retry = insufficient === null ? null : insufficient + 86400n;
  return {lastPreparationUtc:utc(prepared), earliestPreparationUtc:utc(next),
    cadenceElapsed:next === null || now >= next, lastInsufficientUtc:utc(insufficient),
    insufficientCooldownEndsUtc:utc(retry), insufficientCooldownElapsed:retry === null || now >= retry};
}

// Mirror liquidity.rs, reserve_withdrawal.rs and jito_withdrawal_preparation.rs.
// A delayed quote is a single split before cooldown. The validator and the
// actual partition still have to be authenticated by the program.
function estimate(state,profile='release') {
  assert(typeof profile === 'string' && Object.hasOwn(DIRECT_BPS,profile),'unknown direct cost profile');
  const directLimitBps = DIRECT_BPS[profile];
  const {units, queue, hwm, pending, prior, pool, operational, legRent, minimumDelegation} = state;
  [units,queue,hwm,pending,prior,operational,legRent,minimumDelegation].forEach(checked);
  if (!pool) return {gate:'MISSING_POOL'};
  const {total,supply,mint} = pool;
  [total,supply,mint].forEach(checked);
  assert(total && supply && units <= mint && mint <= supply, 'invalid supply');
  for (const {numerator,denominator} of [pool.solFee,pool.stakeFee]) {
    assert(checked(numerator) <= checked(denominator), 'invalid withdrawal fee');
  }
  if (!pool.current) return {gate:'STALE_POOL', error:6046};
  const book = x => checked(checked(x)*total/supply);
  const position = book(units);
  const historical = checked(position+queue);
  const gross = positive(checked(historical+prior)-hwm);
  const [htfp,compound,team,kif] = [5900n,1950n,1950n,200n].map(bps => gross*bps/10000n);
  const outgoing = htfp+team+kif, splitDust = gross-outgoing-compound;
  const pendingUsed = min(outgoing,pending), priorUsed = min(outgoing-pendingUsed,prior);
  const gap = outgoing-pendingUsed-priorUsed;
  const route = !outgoing ? null : !gap ? 'PIV1PD01' : gap < LIMIT ? 'PIV1RS01' : 'PIV1PW01';
  const base = {profile,directLimitBps,historical,hwm,gross,liquidResources:checked(pending+prior),htfp,compound,team,kif,splitDust,outgoing,pending,prior,
    pendingUsed,priorUsed,shortfall:gap,route};
  if (!outgoing) return {...base, gate:gross ? 'ZERO_OUTGOING' : 'NO_YIELD'};
  const direct = route === 'PIV1RS01';
  const delayed = route === 'PIV1PW01';
  if (direct && pool.restricted) return {...base,gate:'WITHDRAW_AUTHORITY_REQUIRED',error:6018};
  // Invert the remaining book floor, never floor the spent units alone.
  const spent = units - ceil(positive(position-gap)*supply,total);
  const input = gap ? spent : 0n;
  const debit = position-book(units-input);
  const conversionDust = gap-debit;
  const proposedHwm = checked(hwm+compound+splitDust+conversionDust);
  const residual = checked(book(units-input)+queue+prior-priorUsed);
  const {numerator:n,denominator:d} = direct ? pool.solFee : pool.stakeFee;
  const feeUnits = n ? ceil(input*n,d) : 0n;
  const burned = input-feeUnits;
  const output = book(burned);
  const cost = checked(debit-output), feeBook = book(feeUnits);
  const quote = {spent:input,debit,feeUnits,burned,output,cost,feeBook,
    rounding:checked(cost-feeBook),conversionDust,proposedHwm,residual,
    escrowAtPreparation:pendingUsed+priorUsed+(delayed ? 0n : output),
    projectedEscrow:pendingUsed+priorUsed+output,
    costBpsCeiling:debit ? ceil(cost*10000n,debit) : null};
  const result = (gate,error=null) => ({...base,quote,gate,error});
  if (direct) {
    if (!input || !debit) return result('NO_POSITIVE_INPUT',6074);
    if (!output) return result('NO_NATIVE_OUTPUT',6077);
    assert(output <= debit && debit <= gap);
    // Compare the exact fractions separately. Zero fee may be 0/0 or 0/d.
    quote.poolFeeWithinLimit = n*10000n <= d*directLimitBps;
    quote.totalCostWithinLimit = cost*10000n <= debit*directLimitBps;
    if (!quote.poolFeeWithinLimit) return result('POOL_FEE_LIMIT',6077);
    if (!quote.totalCostWithinLimit) return result('TOTAL_COST_LIMIT',6077);
  }
  if (delayed) {
    quote.firstLegRent = legRent;
    quote.rentDeficit = positive(legRent-operational);
    quote.cooldown = 'STAKE_INACTIVITY_REQUIRED';
    if (quote.rentDeficit) return result('OPERATIONAL_RENT',6020);
    if (!minimumDelegation || pool.sourceCapacityLamports == null) return result('SOURCE_CHECK_REQUIRED');
    if (checked(pool.sourceCapacityLamports) < minimumDelegation) return result('SOURCE_TOO_SMALL',6053);
    if (output < minimumDelegation) return result('TARGET_BELOW_TECHNICAL_MINIMUM');
    if (output > pool.sourceCapacityLamports) return result('PARTITION_CHECK_REQUIRED');
  }
  if (residual < proposedHwm) return result('RESIDUAL_COVERAGE',6064);
  if (direct) {
    if (supply === burned) return result('EMPTY_POST_SUPPLY');
    quote.postCpiResidual = checked((units-input)*(total-output)/(supply-burned)+queue+prior-priorUsed);
    if (quote.postCpiResidual < proposedHwm) return result('POST_CPI_COVERAGE',6064);
    if (checked(pool.reserveAvailable) < output) return result('RESERVE_LIQUIDITY',6076);
  }
  return result('QUOTE_FITS');
}

function profiles(state, status, profile='release') {
  // Active rounds settle from their own frozen receipts. Never reprice them.
  const projected = name => status.idle ? estimate(state,name) : {gate:'ACTIVE_ROUND'};
  const december = projected('december'), release = projected('release');
  assert(profile === 'december' || profile === 'release','unknown observer profile');
  const distribution = profile === 'december' ? december : release;
  const limits = [];
  if (!status.idle) limits.push('ACTIVE_ROUND');
  if (status.paused) limits.push('PAUSED');
  if (!status.reconciled) limits.push('CUSTODY_RECONCILIATION_REQUIRED');
  if (!status.cadenceElapsed) limits.push('CADENCE_6038');
  if (distribution.gate === 'TARGET_BELOW_TECHNICAL_MINIMUM' && !status.insufficientCooldownElapsed)
    limits.push('INSUFFICIENT_RETRY_6039');
  const gates = ({gate}) => gate === 'QUOTE_FITS' || limits.includes(gate) ? limits : [...limits,gate];
  return {distribution,gates:{december:gates(december),release:gates(release),
    historicalDefault:december.route === 'PIV1RS01' ? [...limits,'NO_COMPILED_ROUTE'] : gates(december)}};
}

function nextAction(limits) {
  if (!limits.length) return 'REVIEW_FRESH_QUOTE';
  if (limits.includes('STALE_POOL') || limits.includes('MISSING_POOL')) return 'REFRESH_CURRENT_EPOCH_POOL';
  if (limits.includes('CUSTODY_RECONCILIATION_REQUIRED')) return 'RECONCILE_CUSTODY';
  if (limits.includes('ACTIVE_ROUND')) return 'CHECK_FROZEN_ROUND';
  if (limits.includes('PAUSED')) return 'WAIT_FOR_UNPAUSED_STATE';
  if (limits.includes('CADENCE_6038')) return 'RECHECK_AT_EARLIEST_PREPARATION_UTC';
  if (limits.includes('INSUFFICIENT_RETRY_6039')) return 'RECHECK_TECHNICAL_MINIMUM_AFTER_COOLDOWN';
  if (limits.includes('RESERVE_LIQUIDITY')) return 'RECHECK_AFTER_RESERVE_REPLENISHMENT';
  if (limits.includes('POOL_FEE_LIMIT')) return 'RECHECK_AFTER_OFFICIAL_FEE_CHANGE';
  if (limits.some(g=>['NO_POSITIVE_INPUT','NO_NATIVE_OUTPUT','TOTAL_COST_LIMIT','NO_YIELD','ZERO_OUTGOING'].includes(g)))
    return 'WAIT_FOR_CHANGED_YIELD_OR_QUOTE';
  if (limits.includes('OPERATIONAL_RENT')) return 'VERIFY_SEPARATE_OPERATIONAL_FUNDING';
  return 'HOLD_AND_RECHECK';
}

const gaps = [0n,1n,2n,100n,199n,200n,210n,1000n,16839n,LIMIT-1n,LIMIT,LIMIT+1n];
function fixture(gap) {
  const large = gap > 16839n;
  const supply = large ? 1000000000000n : 3335426200786n;
  return {units:large ? 19000000000n : 111801254n, queue:large ? 0n : 1n,
    hwm:large ? 17000000000n : 150000998n, prior:0n,
    pending:!gap ? 1000000000n : (large ? 1610000000n : 16839n)-gap,
    operational:10000000n, legRent:5004240n, minimumDelegation:1000000000n,
    pool:{total:large ? supply : 4475683546497n, supply,mint:supply,current:true,
      solFee:{numerator:1n,denominator:1000n},stakeFee:{numerator:0n,denominator:1n},
      restricted:false,reserveAvailable:10000000000n,sourceCapacityLamports:5000000000n}};
}
function report() {
  const clear = {idle:true,paused:false,reconciled:true,cadenceElapsed:true,insufficientCooldownElapsed:true};
  const cases = gaps.map(gap => {
    const {distribution,gates} = profiles(fixture(gap),clear);
    assert.equal(distribution.shortfall,gap);
    return {...distribution,profiles:gates,nextAction:nextAction(gates.release)};
  });
  const constrained = fixture(16839n);
  constrained.pool.reserveAvailable = 16820n;
  const stale = fixture(16839n);
  stale.pool.current = false;
  return {evidence:'OFFLINE_PROJECTION', units:'lamports and raw pool units, before network fees',
    examples:{small:fixture(16839n),large:fixture(LIMIT)}, cases,
    controls:{missing:estimate({...stale,pool:null}), stale:estimate(stale),
      liquidity:estimate(constrained),replenished:estimate(fixture(16839n)),
      cadence:profiles(fixture(0n),{...clear,cadenceElapsed:false}).gates,
      rent:estimate({...fixture(LIMIT),operational:0n})},
    directLimitBps:DIRECT_BPS,
    launch:{ready:false,defaultFeatures:[],releaseSelectors:['PIV1PD01','PIV1RS01','PIV1PW01'],
      decemberFeatures:['testnet-bounded-recovery','testnet-direct-reserve-prototype'],
      historicalDefaultV3UnsupportedInterval:[1n,LIMIT-1n],
      open:['atomic startup','deployment identities and wallet authentication','operational rent','independent review'],
      m4:'WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED',m5:'RETIRED_BY_FOUNDER_NOT_PASSED',publicD114:'SUSPENDED'}};
}
module.exports = {DIRECT_BPS,estimate,profiles,nextAction,timing,fixture,report,json,utc};
if (require.main === module) console.log(json(report()));
