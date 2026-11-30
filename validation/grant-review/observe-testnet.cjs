'use strict';
// Read-only observation of the isolated 30 November instance. No signer or transaction submission.
const assert = require('node:assert/strict');
const {createHash} = require('node:crypto');
const {createRequire} = require('node:module');
const sdk = createRequire(require.resolve('../../spikes/task-0.4-jito/package.json'));
const {PublicKey, Message, SystemProgram} = sdk('@solana/web3.js');
const {StakePoolLayout} = sdk('@solana/spl-stake-pool');
const layout = require('../rent-v2-client/state-inspect-v2.cjs');
const previous = require('../../docs/evidence/piv1-direct-reserve/public-readback.json');
const {IDS} = require('../../clients/cli/distribution-plan.cjs');
const endpoint = 'https://api.testnet.solana.com';
const config = {commitment: 'finalized'};
const loader = 'BPFLoaderUpgradeab1e11111111111111111111111';
const programData = 'Fr7sxef6YNEbN5k35tV3PCtG6r6CtNRY4MPNFsX2atVZ';
const vault0 = '7h92e5jpcFZSTqtpyUJzKMfA5jVkG6scaMk7dUKXSsbJ';
const kw = '4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna';
const keys = Object.fromEntries(Object.entries(layout.deriveTopology(previous.program)).map(([role, v]) => [role, v.address]));
const n = v => BigInt(v.toString());
const min = (a, b) => a < b ? a : b;
const max = (a, b) => a > b ? a : b;
const digest = b => createHash('sha256').update(b).digest('hex');
const pk = b => new PublicKey(b).toBase58();
const time = sec => new Date(Number(sec) * 1000).toISOString();
async function rpc(method, params = []) {
  const response = await fetch(endpoint, {method:'POST', redirect:'error', headers:{'Content-Type':'application/json'},
    body:JSON.stringify({jsonrpc:'2.0',id:1,method,params})});
  assert(response.ok, method + ' HTTP ' + response.status);
  const json = await response.json();
  assert(!json.error, JSON.stringify(json.error));
  return json.result;
}
function outgoing(gross) {
  return gross*5900n/10000n + gross*1950n/10000n + gross*200n/10000n;
}
function minimumGross(needed) {
  let lo = 0n, hi = 2n*(needed+3n);
  while (lo < hi) {
    const mid = (lo+hi)/2n;
    if (outgoing(mid)<needed) lo=mid+1n; else hi=mid;
  }
  return lo;
}
async function main() {
  assert.equal(await rpc('getGenesisHash'), previous.genesis);
  const validators = 'G5N6K3qW86GSkNEpywcbJk42LjEZoshzECFg1LNVjSLa';
  const reserve = 'CzKqc9cs4XpyG6y4peQgk3vBjPyqhktmfqaMuMBCXCqm';
  const manager = '8yoigZfzZ1nNaadumY9uPVD118225UYHTDpmjpr2nrSa';
  const addresses = [...new Set([previous.program,programData,kw,IDS.pool,IDS.mint,IDS.poolProgram,IDS.clock,validators,reserve,manager,...Object.values(keys)])];
  const [batch,stakeRent,legRent,minimum,block] = await Promise.all([
    rpc('getMultipleAccounts',[addresses,{...config,encoding:'base64'}]),
    rpc('getMinimumBalanceForRentExemption',[200,config]),rpc('getMinimumBalanceForRentExemption',[263,config]),
    rpc('getStakeMinimumDelegation',[config]),rpc('getLatestBlockhash',[config])]);
  const rows = new Map(addresses.map((a,i) => [a,batch.value[i]]));
  function data(a, owner, executable=false) {
    const row=rows.get(a); assert(row && row.owner===owner && row.executable===executable,a);
    return Buffer.from(row.data[0],'base64');
  }
  function cash(a) { assert.equal(data(a,IDS.system).length,0);return n(rows.get(a).lamports); }
  const body = data(programData,loader);
  assert.equal(body.readUInt32LE(0),3);assert.equal(body[12],1);assert.equal(pk(body.subarray(13,45)),vault0);
  const program = data(previous.program,loader,true);
  assert.equal(program.readUInt32LE(0),2);assert.equal(pk(program.subarray(4)),programData);
  assert.equal(body.length,891816+45);assert.equal(digest(body.subarray(45)),previous.candidate);
  const c = layout.decodeConfig(data(keys.config,previous.program)).value;
  const round = layout.decodeDistribution(data(keys.active_distribution,previous.program)).value;
  assert.equal(c.version,2);assert.equal(round.version,3);
  for (const [role,address] of Object.entries(keys)) if (role!=='config') assert.equal(c[role],address);
  assert.deepEqual([c.stake_pool_program,c.stake_pool,c.jitosol_mint,c.reserve_stake,c.manager_fee_account,c.validator_list],
    [IDS.poolProgram,IDS.pool,IDS.mint,reserve,manager,validators]);
  assert(rows.get(IDS.poolProgram).executable);
  const pool=StakePoolLayout.decode(data(IDS.pool,IDS.poolProgram));
  assert.equal(pool.accountType,1);
  assert.deepEqual([pool.poolMint,pool.reserveStake,pool.managerFeeAccount,pool.validatorList,pool.tokenProgramId].map(k=>k.toBase58()),[IDS.mint,reserve,manager,validators,IDS.token]);
  const total=n(pool.totalLamports),supply=n(pool.poolTokenSupply);
  assert(total>0n && supply>0n);
  const authority=PublicKey.findProgramAddressSync([new PublicKey(IDS.pool).toBuffer(),Buffer.from('withdraw')],new PublicKey(IDS.poolProgram))[0].toBase58();
  const clock = data(IDS.clock,'Sysvar1111111111111111111111111111111111111');
  const epoch=clock.readBigUInt64LE(16),now=clock.readBigInt64LE(32);
  const mint=data(IDS.mint,IDS.token);assert.equal(mint.length,82);assert.equal(mint.readUInt32LE(0),1);assert.equal(pk(mint.subarray(4,36)),authority);
  assert.equal(mint[44],9);assert.equal(mint[45],1);assert(mint.readBigUInt64LE(36)<=supply);
  const reserveBytes=data(reserve,IDS.stake);assert.equal(reserveBytes.readUInt32LE(0),1);assert.equal(pk(reserveBytes.subarray(12,44)),authority);assert.equal(pk(reserveBytes.subarray(44,76)),authority);
  const list=data(validators,IDS.poolProgram);assert.equal(list[0],2);const count=list.readUInt32LE(5);assert(count<=list.readUInt32LE(1) && 9+73*count<=list.length);
  const preferred=pool.preferredWithdrawValidatorVoteAddress?.toBase58()||null;
  const entries=Array.from({length:count},(_,i)=>{
    const b=list.subarray(9+i*73,9+(i+1)*73);
    return {vote:pk(b.subarray(41,73)),activeLamports:b.readBigUInt64LE(0),epoch:b.readBigUInt64LE(16),status:b[40]};
  });
  function tokens(k) {
    const b=data(keys[k],IDS.token);assert.equal(b.length,165);assert.equal(pk(b.subarray(0,32)),IDS.mint);
    assert.equal(pk(b.subarray(32,64)),keys.piv_authority);assert.equal(b[108],1);return b.readBigUInt64LE(64);
  }
  const principal=tokens('principal_jito_vault'),pendingTokens=tokens('pending_jito_vault');
  const native={};
  for (const role of ['operational_sol_vault','principal_sol_queue','pending_sol_vault','distribution_escrow','kif_sol_vault']) {
    native[role]=cash(keys[role])-n(c.technical_storage_reserves_lamports[role]);assert(native[role]>=0n);
  }
  const carry=n(c.next_cycle_yield_lamports),hwm=n(c.protected_principal_hwm_lamports);
  const pending=n(c.accounted_pending_sol_lamports);
  assert.equal(principal,n(c.accounted_historical_jitosol_units));assert.equal(pendingTokens,n(c.accounted_pending_jitosol_units));
  assert.equal(native.pending_sol_vault,pending);assert.equal(native.principal_sol_queue,n(c.accounted_historical_sol_lamports)+carry);
  const valuation=principal*total/supply+n(c.accounted_historical_sol_lamports);
  const gross=max(0n,valuation+carry-hwm),due=outgoing(gross),gap=max(0n,due-pending-carry);
  const threshold=1500000000n, goal=minimumGross(threshold+pending+carry);
  const gate=c.last_successful_preparation_at===null?now:n(c.last_successful_preparation_at)+n(c.minimum_distribution_interval_seconds);
  const interval=n(c.minimum_distribution_interval_seconds);
  const slots=await rpc('getEpochInfo',[config]);
  const epochStart=slots.absoluteSlot-slots.slotIndex;
  // Use actual produced blocks adjacent to the epoch boundaries, including skipped slots.
  const starts=await Promise.all([epochStart-slots.slotsInEpoch,epochStart].map(start =>
    rpc('getBlocksWithLimit',[start,1,config]).then(found=>found[0])));
  const boundaries=await Promise.all(starts.map(slot=>rpc('getBlockTime',[slot])));
  assert(boundaries.every(Number.isSafeInteger));
  const message=Message.compile({payerKey:new PublicKey(kw),recentBlockhash:block.value.blockhash,instructions:[
    SystemProgram.transfer({fromPubkey:new PublicKey(kw),toPubkey:new PublicKey(kw),lamports:0})]});
  const fee=(await rpc('getFeeForMessage',[Buffer.from(message.serialize()).toString('base64'),config])).value;
  assert(fee>0);
  const stakeFee={numerator:n(pool.stakeWithdrawalFee.numerator),denominator:n(pool.stakeWithdrawalFee.denominator)};
  const legRentNeeded=n(stakeRent+legRent);
  // Illustrative book of 200 SOL in historical JitoSOL; a deposit alone never provides this yield.
  const exampleUnits=200000000000n*supply/total;
  const book=exampleUnits*total/supply;
  const keptUnits=((book-threshold)*supply+total-1n)/total;
  const spent=exampleUnits-keptUnits;
  const feeUnits=stakeFee.numerator===0n?0n:(spent*stakeFee.numerator+stakeFee.denominator-1n)/stakeFee.denominator;
  const illustrativeDebit=book-keptUnits*total/supply;
  const illustrativeStake=(spent-feeUnits)*total/supply;
  const forecast=[3,5,7].map(rate=>{
    const annual=rate/100,increment=Number(max(0n,goal-gross))/1e9;
    return {assumedSimpleNetAnnualYieldPercent:rate,daysWith200ProductiveSol:increment*365/(200*annual),
      productiveSolForOneCadence:increment*365/(Number(interval)/86400*annual)};
  });
  const result={genesis:previous.genesis,endpoint,finalizedSlot:batch.context.slot,clockUtc:time(now),epoch,program:previous.program,programData,elfSha256:previous.candidate,
    kwPublicKey:kw,kwBalanceLamports:cash(kw),pool:{address:IDS.pool,mint:IDS.mint,totalLamports:total,recordedUnits:supply,actualMintUnits:mint.readBigUInt64LE(36),updateEpoch:n(pool.lastUpdateEpoch),
      stakeWithdrawalFee:stakeFee,solWithdrawalFee:{numerator:n(pool.solWithdrawalFee.numerator),denominator:n(pool.solWithdrawalFee.denominator)},reserveLamports:n(rows.get(reserve).lamports),listCount:count,preferredVote:preferred,preferredEntry:entries.find(e=>e.vote===preferred)||null},
    vault:{config:keys.config,phase:round.lifecycle,paused:c.paused,sequence:c.next_distribution_sequence,principalUnits:principal,pendingUnits:pendingTokens,
      protectedHwmLamports:hwm,cumulativeContributionsLamports:c.cumulative_contribution_value_lamports,permanentCompoundLamports:c.cumulative_permanent_compound_lamports,
      priorCycleYieldLamports:carry,historicalValueLamports:valuation,eligibleGrossLamports:gross,outgoingLamports:due,pendingSolUsed:min(due,pending),
      priorYieldUsed:min(due-min(due,pending),carry),shortfallLamports:gap,economicNativeBalances:native,minimumCadenceSeconds:interval,earliestCadenceUtc:time(gate),
      cadenceRemainingSeconds:max(0n,gate-now),lastInsufficientAttempt:c.last_valid_insufficient_attempt_at},
    admission:{routeThresholdLamports:threshold,minimumGrossForThresholdAtThesePendingAndCarryBalances:goal,additionalGrossLamports:max(0n,goal-gross),
      stakeMinimumDelegationLamports:minimum.value,stakeRentLamports:stakeRent,legMetadataRentLamports:legRent,operationalFundingGapPerFirstLeg:max(0n,legRentNeeded-native.operational_sol_vault),
      poolCurrent:n(pool.lastUpdateEpoch)===epoch,sourceSelectionAndFullQuoteRequired:true,thresholdReached:gap>=threshold},
    estimate:{basis:'Simple net annual yield on productive historical capital, no intervening distribution, constant terms; an assumption, not measured APR. Epoch progress is from a separate finalized read.',
      alternatives:forecast,observedEpochSlotIndex:slots.slotIndex,observedSlotsPerEpoch:slots.slotsInEpoch,observedEpochContextSlot:slots.absoluteSlot,
      previousEpochBoundarySample:starts.map((slot,i)=>({slot,blockTimeUtc:time(boundaries[i])})),
      measuredSecondsBetweenThoseBoundaries:boundaries[1]-boundaries[0],
      illustrativeThresholdSplit:{assumedHistoricalTokenUnits:exampleUnits,bookDebitLamports:illustrativeDebit,spentTokenUnits:spent,
        stakePoolFeeUnits:feeUnits,estimatedNativeStakeBeforeCooldown:illustrativeStake,impliedCostBeforeCooldown:illustrativeDebit-illustrativeStake},
      observedFeePerOneSignerMessageLamports:fee,singleLegTransactions:5,singleLegNetworkFeeEstimateLamports:5*fee,extraTransactionsPerAdditionalLeg:2}};
  console.log(JSON.stringify(result,(_,v)=>typeof v==='bigint'?v.toString():v,2));
}
main().catch(e=>{console.error(e.message);process.exitCode=1;});
