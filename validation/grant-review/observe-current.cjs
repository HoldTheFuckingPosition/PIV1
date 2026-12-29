'use strict';
// One coherent finalized Testnet bank for all identities, Clock
// and balances. Auxiliary price and minimum queries are reported separately.
const assert = require('node:assert/strict');
const {createHash} = require('node:crypto');
const sdk = require('node:module').createRequire(require.resolve('../../spikes/task-0.4-jito/package.json'));
const {PublicKey,Message} = sdk('@solana/web3.js');
const {StakePoolLayout} = sdk('@solana/spl-stake-pool');
const layout = require('../rent-v2-client/state-inspect-v2.cjs');
const release = require('../../docs/evidence/piv1-direct-reserve/cycle.public.json');
const {program,programData,governance:g,dependencyPrograms:deps,custodyAddresses:v} = release;
const {DIRECT_BPS,profiles,nextAction,timing,json,utc} = require('./route-cost.cjs');
// A deployment is one inseparable set of pins. Never learn them from RPC.
const deployments = Object.freeze({
  december:Object.freeze({label:'December 28 Testnet',slot:481619232,bytes:916744,index:4,
    sha256:'32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d',
    transactionSha256:'b9b6db71269bf21d28233e9cbb0add8702ca14c4e83172d9f9aed445a7216945',
    proposalSha256:'6928adafb86c6dcd1bca822d948925c0fa834b17f7710e48427160dcf5a4c07f'}),
  release:Object.freeze({label:'December 29 Testnet',slot:482038499,bytes:916744,index:5,
    sha256:'927668926b0fd11443d3b48f784eeb3d4910f04fec5cd2252e62e241a8b2f97b',
    transactionSha256:'84320d8679867c53e59f3ee6b473243ef6406d64d2fa081180f0189b4b40702e',
    proposalSha256:'dec3d6d4ed7163ed63fee21f01059da81218a931c464c68156b4f48c2d096785'}),
});
const CURRENT = 'release';
function deployment(profile) {
  if (typeof profile !== 'string' || !Object.hasOwn(deployments,profile)) stop('MISMATCH','deployment profile');
  return deployments[profile];
}
const clock = 'SysvarC1ock11111111111111111111111111111111';
const loader = 'BPFLoaderUpgradeab1e11111111111111111111111';
const system = '11111111111111111111111111111111';

const topology = layout.deriveTopology(program);
const hash = data => createHash('sha256').update(data).digest('hex');
const pk = id => new PublicKey(id);
const key = (bytes,at) => pk(bytes.subarray(at,at+32)).toBase58();
const pda = (owner,...seeds) => PublicKey.findProgramAddressSync(seeds,pk(owner));
function num(x) {
  if (typeof x === 'number') assert(Number.isSafeInteger(x));
  return BigInt(x.toString());
}
const rewardKeys = g.members.map((id,i)=>pda(program,Buffer.from('guardian-reward'),
  pk(id).toBuffer(),Buffer.alloc(8),Buffer.of(i)));
function receiptKeys(index) {
  const number = Buffer.alloc(8);
  number.writeBigUInt64LE(BigInt(index));
  const seeds = [Buffer.from('multisig'),pk(g.multisig).toBuffer(),Buffer.from('transaction'),number];
  const addr = (...extra) => pda(deps.CALLER.program,...seeds,...extra)[0].toBase58();
  return {transaction:addr(),proposal:addr(Buffer.from('proposal'))};
}
const addresses = [...new Set([program,programData,g.multisig,g.vault,clock,
  ...Object.values(deployments).flatMap(pin=>Object.values(receiptKeys(pin.index))),
  ...Object.values(deps).flatMap(d=>[d.program,d.programData]), ...Object.values(v),
  ...Object.values(topology).map(d=>d.address), ...rewardKeys.map(([id])=>id.toBase58())])];
const finalized = {commitment:'finalized'};
function stop(status,field) {throw Object.assign(new Error(field),{status,field});}
function requireValue(value,name) {
  if (value === undefined || value === null) stop('MISSING',name);
  return value;
}
function verify(actual,expected,name) {
  if (actual !== expected) stop('MISMATCH',name);
}
async function rpc(method,params=[]) {
  try {
    const response = await fetch('https://api.testnet.solana.com',{method:'POST',redirect:'error',
      headers:{'content-type':'application/json'},signal:AbortSignal.timeout(30000),
      body:JSON.stringify({jsonrpc:'2.0',id:1,method,params})});
    if (response.ok) {
      const body = await response.json();
      if (body.id === 1 && !body.error && body.result != null) return body.result;
    }
  } catch { /* Do not print transport details or the response. */ }
  stop('UNAVAILABLE',method);
}
async function collect(read=rpc,profile=CURRENT) {
  const pin = deployment(profile);
  const genesis = requireValue(await read('getGenesisHash'),'Testnet genesis');
  verify(genesis,release.genesis,'Testnet genesis');
  const block = await read('getLatestBlockhash',[finalized]);
  const floor = requireValue(block?.context?.slot,'finalized floor');
  const batch = await read('getMultipleAccounts',[addresses,{...finalized,minContextSlot:floor,encoding:'base64'}]);
  const slot = requireValue(batch?.context?.slot,'batch slot');
  if (slot <= pin.slot || slot < floor) stop('STALE','finalized bank');
  requireValue(batch.value,'account batch');
  const rows = Object.fromEntries(addresses.map((id,i)=>[id,batch.value[i]]));
  const rents = {};
  for (const size of [0,200,263,1199]) rents[size] = await read('getMinimumBalanceForRentExemption',[size,finalized]);
  const minimum = await read('getStakeMinimumDelegation',[{...finalized,minContextSlot:slot}]);
  // One required signer, no instructions, no wire transaction or wallet access.
  const message = Message.compile({payerKey:pk(g.members[0]),recentBlockhash:block.value.blockhash,instructions:[]});
  const fee = await read('getFeeForMessage',[Buffer.from(message.serialize()).toString('base64'),
    {...finalized,minContextSlot:slot}]);
  return {genesis,slot,rows,rents,minimum,fee};
}
function images(data,pin) {
  const result = {};
  for (const [name,d] of Object.entries({...deps,PIV:{program,programData,elfSha256:pin.sha256}})) {
    const p = data(d.program,loader,true), pd = data(d.programData,loader);
    verify(p.length,36,name+' loader length');
    verify(p.readUInt32LE(0),2,name+' loader');
    verify(key(p,4),d.programData,name+' linkage');
    verify(pda(loader,pk(d.program).toBuffer())[0].toBase58(),d.programData,name+' PDA');
    verify(pd.readUInt32LE(0),3,name+' ProgramData');
    const digest = hash(pd.subarray(45));
    const slot = pd.readBigUInt64LE(4);
    if (name === 'PIV') {
      verify(pd[12],1,'upgrade authority option');
      verify(key(pd,13),g.vault,'upgrade authority');
      verify(pd.length,pin.bytes+45,'PIV length');
      verify(slot,BigInt(pin.slot),'deployment slot');
    }
    verify(digest,d.elfSha256,name+' ELF');
    result[name] = {program:d.program,programData:d.programData,slot,bytes:pd.length-45,sha256:digest};
  }
  return result;
}

function upgradeReceipt(data,pin) {
  const {proposal,transaction} = receiptKeys(pin.index);
  const p = data(proposal,deps.CALLER.program), tx = data(transaction,deps.CALLER.program);
  verify(hash(tx),pin.transactionSha256,'Vault transaction');
  verify(hash(p),pin.proposalSha256,'executed proposal');
  verify(p.subarray(0,8).toString('hex'),'1a5ebdbb74883521','proposal discriminator');
  verify(tx.subarray(0,8).toString('hex'),'a8faa264510ea2cf','Vault transaction discriminator');
  for (const [bytes,offset] of [[p,40],[tx,72]]) {
    verify(key(bytes,8),g.multisig,'upgrade multisig');
    verify(bytes.readBigUInt64LE(offset),BigInt(pin.index),'upgrade index');
  }
  verify(p[48],5,'Executed status');
  verify(p.readUInt32LE(58),4,'approval count');
  const approvals = Array.from({length:4},(_,i)=>key(p,62+32*i));
  assert(new Set(approvals).size === 4 && approvals.every(id=>g.members.includes(id)));
  verify(p.readBigUInt64LE(190),0n,'rejected and cancelled votes');
  verify(tx[81],0,'upgrade vault index');
  // One Vault 0 signer, four writable non-signers, no ephemeral signer or ALT.
  verify(tx.subarray(83,94).toString('hex'),'0000000001000408000000','upgrade message header');
  const keys = Array.from({length:8},(_,i)=>key(tx,94+32*i));
  assert.equal(new Set(keys).size,8);
  assert.deepEqual(keys.slice(0,3),[g.vault,programData,program]);
  assert.deepEqual(keys.slice(5),['SysvarRent111111111111111111111111111111111',clock,loader]);
  // One Loader Upgrade with the pinned buffer, refund recipient and authority.
  verify(tx.subarray(350).toString('hex'),'01000000070700000001020304050600040000000300000000000000','Loader Upgrade');
  return {proposal,transaction,approvals,buffer:keys[3],refundRecipient:keys[4],
    proposalSha256:pin.proposalSha256,transactionSha256:pin.transactionSha256};
}

function guardians(data,config,now,pin) {
  const owner = deps.CALLER.program;
  const ms = data(g.multisig,owner);
  const marker = Buffer.from('multisig');
  const [addr,bump] = pda(owner,marker,marker,pk(g.members[0]).toBuffer());
  verify(addr.toBase58(),g.multisig,'multisig PDA');
  verify(pda(owner,marker,addr.toBuffer(),Buffer.from('vault'),Buffer.of(0))[0].toBase58(),g.vault,'Vault 0');
  const receipt = upgradeReceipt(data,pin);
  verify(ms.length,330,'multisig size');
  verify(ms.subarray(0,8).toString('hex'),'e07479ba44a14fec','multisig discriminator');
  verify(key(ms,8),g.members[0],'create key');
  verify(key(ms,40),system,'config authority');
  verify(ms.readUInt16LE(72),4,'threshold');
  verify(ms.readUInt32LE(74),0,'timelock');
  verify(ms.readBigUInt64LE(78),BigInt(pin.index),'governance index');
  verify(ms.readBigUInt64LE(86),0n,'stale index');
  verify(ms[94],0,'rent collector');
  verify(ms[95],bump,'multisig bump');
  verify(ms.readUInt32LE(96),6,'membership');
  const registry = data(config.guardian_registry,program);
  verify(registry.length,210,'registry size');
  verify(registry.subarray(0,9).toString('hex'),'480efe024ce9615c01','registry header');
  verify(registry[9],config.bumps.guardian_registry,'registry bump');
  verify(registry.readBigUInt64LE(10),0n,'registry revision');
  verify(config.guardian_registry_revision,'0','Config registry revision');
  assert(now >= num(config.kif_anchor_timestamp));
  const period = (now-num(config.kif_anchor_timestamp))/2592000n;
  let active = 0, claims = 0n;
  for (const [i,id] of g.members.entries()) {
    verify(key(ms,100+33*i),id,'member');
    verify(ms[132+33*i],7,'permissions');
    verify(key(registry,18+32*i),id,'guardian');
    const [reward,bump] = rewardKeys[i], state = data(reward.toBase58(),program);
    verify(state.length,84,'reward size');
    verify(state.subarray(0,9).toString('hex'),'a96d59114bab692701','reward header');
    verify(state[9],bump,'reward bump');
    verify(state[10],i,'guardian index');
    verify(state.readBigUInt64LE(11),0n,'reward revision');
    verify(key(state,19),id,'reward guardian');
    assert(state[51] <= 1);
    if (state[51]) {
      const heartbeat = state.readBigUInt64LE(52);
      assert(heartbeat <= period);
      if (heartbeat === period) active++;
    }
    const at = 52+8*state[51], amount = state.readBigUInt64LE(at);
    verify(amount,state.readBigUInt64LE(at+8)-state.readBigUInt64LE(at+16),'claim reconciliation');
    claims += amount;
  }
  verify(claims,num(config.kif_claim_liability_lamports),'total claims');
  verify(num(config.cumulative_kif_credited_lamports)-num(config.cumulative_kif_claimed_lamports),
    claims,'cumulative claims');
  return {multisig:g.multisig,authority:g.vault,index:pin.index,...receipt,threshold:4,members:g.members,
    permissions:7,timelockSeconds:0,independentCustody:'UNVERIFIED',period,active,claims};
}

function protocol(data,b,epoch) {
  const p = StakePoolLayout.decode(data(v.stake_pool,deps.POOL.program));
  const [withdraw,bump] = pda(deps.POOL.program,pk(v.stake_pool).toBuffer(),Buffer.from('withdraw'));
  const authority = withdraw.toBase58();
  verify(p.accountType,1,'pool type');
  verify(p.stakeWithdrawBumpSeed,bump,'withdraw bump');
  for (const [k,value] of Object.entries({poolMint:v.jitosol_mint,reserveStake:v.reserve_stake,
    validatorList:v.validator_list,managerFeeAccount:v.manager_fee_account,tokenProgramId:deps.TOKEN.program}))
    verify(p[k].toBase58(),value,k);
  assert(!num(p.lockup.epoch) && !num(p.lockup.unixTimestamp) && p.lockup.custodian.toBase58() === system);
  const mint = data(v.jitosol_mint,deps.TOKEN.program);
  assert(mint.length === 82 && mint.readUInt32LE() === 1 && key(mint,4) === authority &&
    mint[44] === 9 && mint[45] === 1 && !mint.readUInt32LE(46));
  const reserve = data(v.reserve_stake,deps.STAKE.program);
  assert(reserve.length === 200 && reserve.readUInt32LE() === 1 && key(reserve,12) === authority &&
    key(reserve,44) === authority && reserve.subarray(76,124).every(x=>!x));
  const storedRent = reserve.readBigUInt64LE(4), runtimeRent = num(b.rents[200]);
  const reserveFloor = storedRent > runtimeRent ? storedRent : runtimeRent;
  const reserveLamports = num(b.rows[v.reserve_stake].lamports);
  assert(reserveLamports >= reserveFloor);
  const list = data(v.validator_list,deps.POOL.program);
  const count = list.readUInt32LE(5), capacity = list.readUInt32LE(1);
  assert(list[0] === 2 && capacity && count <= capacity && Math.floor((list.length-9)/73) === capacity);
  let currentActiveEntries = 0;
  for (let i=0; i<count; i++) {
    const offset = 9+73*i;
    if (list[offset+40] === 0 && list.readBigUInt64LE(offset+16) === epoch) currentActiveEntries++;
  }
  const fee = x => {
    const numerator = num(x.numerator), denominator = num(x.denominator);
    if (numerator > denominator) stop('MISMATCH','pool fee');
    return {numerator,denominator};
  };
  return {address:v.stake_pool,mintAddress:v.jitosol_mint,total:num(p.totalLamports),supply:num(p.poolTokenSupply),
    mint:mint.readBigUInt64LE(36),updateEpoch:num(p.lastUpdateEpoch),current:num(p.lastUpdateEpoch) === epoch,
    reserveLamports,reserveFloor,reserveAvailable:reserveLamports-reserveFloor,
    solFee:fee(p.solWithdrawalFee),stakeFee:fee(p.stakeWithdrawalFee),restricted:Boolean(p.solWithdrawAuthority),
    solDepositFee:fee(p.solDepositFee),restrictedDeposit:Boolean(p.solDepositAuthority),
    preferredVote:p.preferredWithdrawValidatorVoteAddress?.toBase58() ?? null,count,currentActiveEntries};
}

function inspect(b,profile=CURRENT) {
  const pin = deployment(profile);
  verify(b.genesis,release.genesis,'Testnet genesis');
  const {slot,rows,rents} = b;
  assert(Number.isSafeInteger(requireValue(slot,'account slot')));
  requireValue(rows,'account batch');
  for (const size of [0,200,263]) assert(num(requireValue(rents?.[size],'rent '+size)) > 0n);
  for (const name of ['fee','minimum']) {
    if (requireValue(b[name]?.context?.slot,name+' slot') < slot) stop('STALE',name);
    assert(num(requireValue(b[name].value,name)) > 0n);
  }
  function data(id,owner,executable=false) {
    const row = requireValue(rows[id],id);
    verify(row.owner,owner,id+' owner');
    verify(row.executable,executable,id+' executable');
    assert(Number.isSafeInteger(row.lamports) && row.lamports >= 0);
    verify(row.data[1],'base64','encoding');
    const bytes = Buffer.from(row.data[0],'base64');
    verify(bytes.length,row.space,id+' size');
    return bytes;
  }
  const sys = data(clock,'Sysvar1111111111111111111111111111111111111');
  verify(sys.length,40,'Clock size');
  const now = sys.readBigInt64LE(32), epoch = sys.readBigUInt64LE(16);
  if (slot <= pin.slot || sys.readBigUInt64LE(0) !== num(slot)) stop('STALE','Clock context');
  const programs = images(data,pin);
  const c = layout.decodeConfig(data(topology.config.address,program)).value;
  const header = data(topology.active_distribution.address,program);
  const r = layout.decodeDistribution(header).value;
  verify(c.version,2,'Config version');
  verify(r.version,3,'distribution version');
  verify(r.bump,topology.active_distribution.bump,'distribution bump');
  for (const [role,{address,bump}] of Object.entries(topology)) {
    if (role !== 'config') verify(c[role],address,role);
    verify(c.bumps[role],bump,role+' bump');
  }
  for (const [role,id] of Object.entries(v)) verify(c[role],id,role);
  verify(c.token_program,deps.TOKEN.program,'token program');
  verify(c.stake_program,deps.STAKE.program,'stake program');
  verify(c.system_program,system,'system program');
  assert.deepEqual([c.htfp_reserve_bps,c.permanent_compound_bps,c.team_owner_pool_bps,c.kif_bps,
    c.basis_points_denominator,c.configured_slippage_bps,c.slippage_hard_cap_bps],[5900,1950,1950,200,10000,1,1]);
  assert.deepEqual([c.minimum_distribution_interval_seconds,c.insufficient_retry_cooldown_seconds,
    c.kif_period_seconds],['864000','86400','2592000']);
  const governance = guardians(data,c,now,pin);
  const pool = protocol(data,b,epoch);
  const cash = id => {verify(data(id,system).length,0,id+' data');return num(rows[id].lamports);};
  if (rows[v.piv_authority]) cash(v.piv_authority);
  const recipients = [c.htfp_recipient,c.team_owner_recipient].map(address=>({address,lamports:cash(address)}));
  const native = {}, reserves = c.technical_storage_reserves_lamports;
  for (const [role,reserve] of Object.entries(reserves)) {
    native[role] = cash(v[role])-num(reserve);
    assert(native[role] >= 0n);
  }
  function tokens(id,principal) {
    const t = data(id,deps.TOKEN.program);
    assert(t.length === 165 && key(t,0) === v.jitosol_mint && t[108] === 1 && !t.readUInt32LE(109));
    if (principal) assert(key(t,32) === v.piv_authority && !t.readUInt32LE(72) &&
      !t.readBigUInt64LE(121) && !t.readUInt32LE(129));
    return t.readBigUInt64LE(64);
  }
  tokens(v.manager_fee_account,false);
  const units = tokens(v.principal_jito_vault,true), pendingUnits = tokens(v.pending_jito_vault,true);
  assert(units+pendingUnits <= pool.mint && pool.mint <= pool.supply && pool.supply && pool.total);
  const hwm = num(c.protected_principal_hwm_lamports), pending = num(c.accounted_pending_sol_lamports);
  const queue = num(c.accounted_historical_sol_lamports), prior = num(c.next_cycle_yield_lamports);
  const kifCarry = num(c.collective_kif_carry_lamports);
  const idle = r.lifecycle === 'Idle';
  const timingInfo = timing(now,c.last_successful_preparation_at === null ? null : num(c.last_successful_preparation_at),
    c.last_valid_insufficient_attempt_at === null ? null : num(c.last_valid_insufficient_attempt_at));
  const issues = [];
  if (Object.values(reserves).some(n=>num(n)<num(rents[0]))) issues.push('TECHNICAL_RENT_DEFICIT');
  if (native.kif_sol_vault !== governance.claims+kifCarry) issues.push('KIF_BALANCE');
  if (idle) {
    assert(!r.recovery_flags && !r.recovery && !r.swap && !r.settlement_recorded && r.active_sequence === '0');
    // Skip the Idle header and optional eleven-word completed summary.
    assert(header.subarray(23+(r.last_completed ? 88 : 0),924).every(x=>!x));
    verify(num(c.next_distribution_sequence),r.last_completed ? num(r.last_completed.sequence)+1n : 0n,'sequence');
    if (units !== num(c.accounted_historical_jitosol_units) || pendingUnits !== num(c.accounted_pending_jitosol_units)
      || native.principal_sol_queue !== queue+prior || native.pending_sol_vault !== pending
      || native.distribution_escrow !== 0n) issues.push('IDLE_CUSTODY');
  } else {
    verify(num(c.next_distribution_sequence),num(r.active_sequence)+1n,'active sequence');
  }
  const legRent = num(rents[200])+num(rents[263]), operational = native.operational_sol_vault;
  const minimumDelegation = num(b.minimum.value);
  const {distribution,gates} = profiles({units:num(c.accounted_historical_jitosol_units),queue,hwm,pending,
    prior,pool,operational,legRent,minimumDelegation},{idle,paused:c.paused,reconciled:!issues.length,...timingInfo},profile);
  const fee = num(b.fee.value);
  const limits = [...new Set([...issues,...gates[profile]])];
  const action = nextAction(limits);
  const nextCheckUtc = action === 'RECHECK_AT_EARLIEST_PREPARATION_UTC' ? timingInfo.earliestPreparationUtc
    : action === 'RECHECK_TECHNICAL_MINIMUM_AFTER_COOLDOWN' ? timingInfo.insufficientCooldownEndsUtc : null;
  return {status:!pool.current ? 'STALE' : issues.length ? 'HOLD' : 'OBSERVED',profile:pin.label,
    directLimitBps:DIRECT_BPS[profile],
    genesis:b.genesis,finalizedSlot:slot,clockUtc:utc(now),epoch,programs,governance,pool,recipients,
    vault:{config:topology.config.address,configVersion:c.version,distribution:c.active_distribution,version:r.version,
      phase:r.lifecycle,paused:c.paused,nextSequence:c.next_distribution_sequence,
      cumulativeContributions:c.cumulative_contribution_value_lamports,hwm,units,queue,pending,pendingUnits,
      priorCycleYield:prior,operationalSurplus:operational,kifDebt:governance.claims,kifCarry,native,reserves},
    timing:timingInfo,distribution,gates,limits,
    costs:{singleSignature:fee,feeSlot:b.fee.context.slot,liquidOrDirectThreeCalls:3n*fee,
      delayedOneLegFiveCalls:5n*fee,minimumDelegation,minimumSlot:b.minimum.context.slot,
      stakeRent:rents[200],legMetadataRent:rents[263],operationalDeficit:legRent>operational ? legRent-operational : 0n},
    nextAction:action,nextCheckUtc,readOnly:true,launchReady:false};
}
module.exports = {CURRENT,deployments,collect,inspect};
if (require.main === module) {
  collect().then(snapshot=>{
    const report = inspect(snapshot);
    console.log(json(report));
    if (report.status !== 'OBSERVED') process.exitCode = 1;
  }).catch(e=>{
    console.error(json({status:e.status || 'MISMATCH',field:e.field || 'invalid account data',nextAction:'HOLD_AND_RECHECK'}));
    process.exitCode = 1;
  });
}
