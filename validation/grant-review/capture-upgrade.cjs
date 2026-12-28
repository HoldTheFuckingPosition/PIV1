'use strict';
// Finalized public accounts for an isolated Bank replay. No transaction or key access.
const assert = require('node:assert/strict');
const {createHash} = require('node:crypto');
const {createRequire} = require('node:module');
const sdk = createRequire(require.resolve('../../spikes/task-0.4-jito/package.json'));
const {PublicKey} = sdk('@solana/web3.js');
const {StakePoolLayout} = sdk('@solana/spl-stake-pool');
const layout = require('../rent-v2-client/state-inspect-v2.cjs');
const release = require('../../docs/evidence/piv1-direct-reserve/cycle.public.json');
const {program, programData, governance, dependencyPrograms: deps, custodyAddresses: vault} = release;
const hash = data => createHash('sha256').update(data).digest('hex');
const key = b => new PublicKey(b).toBase58();
const pk = (b, i) => key(b.subarray(i, i + 32));
const loader = 'BPFLoaderUpgradeab1e11111111111111111111111';
const minExtension = 'YbbRLkvenrocjGPGyoQE4wjnvYzTgfsk38NFmcYK7a5';
const clock = 'SysvarC1ock11111111111111111111111111111111';
const topology = layout.deriveTopology(program);
const fixed = Object.keys(release.scopeAndActualBudget.protectedPublicAccountSnapshots);
async function read(method, params = []) {
  const response = await fetch('https://api.testnet.solana.com', {
    method:'POST', redirect:'error', signal:AbortSignal.timeout(30000),
    headers:{'Content-Type':'application/json'},
    body:JSON.stringify({jsonrpc:'2.0', id:1, method, params}),
  });
  assert(response.ok, String(response.status));
  const body = await response.json();
  assert(!body.error, JSON.stringify(body.error));
  return body.result;
}
async function main() {
  const genesis = await read('getGenesisHash');
  assert.equal(genesis, release.genesis);
  const keys = [...new Set([program, programData, ...fixed, ...Object.values(vault), clock, minExtension,
    governance.multisig, governance.proposalAccount, governance.vaultTransaction,
    ...Object.values(deps).flatMap(d => [d.program, d.programData])])];
  const batch = await read('getMultipleAccounts', [keys, {commitment:'finalized',encoding:'base64'}]);
  const rows = Object.fromEntries(keys.map((k,i)=>[k,batch.value[i]]));
  function data(address, owner, executable = false) {
    const row = rows[address];
    assert(row && row.owner === owner && row.executable === executable, address);
    assert(Number.isSafeInteger(row.lamports));
    const b = Buffer.from(row.data[0], 'base64');
    assert.equal(b.length, row.space);
    return b;
  }
  const images = {};
  for (const [name, d] of Object.entries({...deps, PIV:{program, programData, elfSha256:release.installedElfSha256}})) {
    const p = data(d.program, loader, true), pd = data(d.programData, loader);
    assert.equal(p.readUInt32LE(),2);
    assert.equal(pk(p,4),d.programData);
    assert.equal(pd.readUInt32LE(),3);
    const digest = hash(pd.subarray(45));
    images[name] = {digest, capacity:pd.length-45, slot:String(pd.readBigUInt64LE(4)), matchesArchive:digest===d.elfSha256};
    if (name==='PIV') {
      assert.equal(pd[12],1);
      assert.equal(pk(pd,13),governance.vault);
      assert.equal(digest,d.elfSha256);
    }
  }
  const config = layout.decodeConfig(data(topology.config.address, program)).value;
  const round = layout.decodeDistribution(data(topology.active_distribution.address, program)).value;
  assert.equal(config.version,2);
  assert.equal(round.version,3);
  assert.equal(config.paused,false);
  assert.equal(round.lifecycle,'Idle');
  assert(Object.values(images).every(image => image.matchesArchive));
  for (const [role, address] of Object.entries(vault)) assert.equal(config[role],address);
  for (const [role, item] of Object.entries(topology)) if (role!=='config') assert.equal(config[role],item.address);
  const ms = data(governance.multisig, deps.CALLER.program);
  assert.deepEqual([...ms.subarray(0,8)], [224,116,121,186,68,161,79,236]);
  assert(ms.subarray(40,72).every(x=>x===0));
  assert.equal(ms.readUInt16LE(72),4);
  assert.equal(ms.readUInt32LE(74),0);
  assert(ms[94]===0 || ms[94]===1);
  const offset = 95+32*ms[94];
  const derive = parts=>PublicKey.findProgramAddressSync(parts,new PublicKey(deps.CALLER.program));
  const seed = Buffer.from('multisig');
  const [addr,bump] = derive([seed,seed,ms.subarray(8,40)]);
  assert.equal(key(addr),governance.multisig);
  assert.equal(ms[offset], bump);
  assert.equal(key(derive([seed,addr.toBuffer(),Buffer.from('vault'),Buffer.of(0)])[0]),governance.vault);
  assert.equal(ms.readUInt32LE(offset+1),6);
  const reg = data(config.guardian_registry,program);
  const members = governance.members.map((member,i)=>{
    const start = offset+5+33*i;
    assert.equal(pk(ms,start),member);
    assert.equal(ms[start+32],7);
    return pk(reg,18+32*i);
  });
  assert.deepEqual([...members].sort(),[...governance.members].sort());
  const pool = StakePoolLayout.decode(data(vault.stake_pool,deps.POOL.program));
  assert.equal(pool.poolMint.toBase58(),vault.jitosol_mint);
  assert.equal(pool.reserveStake.toBase58(),vault.reserve_stake);
  assert.equal(pool.validatorList.toBase58(),vault.validator_list);
  assert.equal(pool.managerFeeAccount.toBase58(),vault.manager_fee_account);
  assert.equal(pool.solDepositFee.numerator.toString(),'0');
  assert(!pool.solDepositAuthority);
  const now = data(clock,'Sysvar1111111111111111111111111111111111111');
  const epoch = now.readBigUInt64LE(16);
  const minimumExtensionFeature = rows[minExtension] ? data(minExtension,'Feature111111111111111111111111111111111111')
    .toString('hex') : null;
  assert.equal(pool.lastUpdateEpoch.toString(),String(epoch));
  const rent = {};
  for (const size of [0,891,924,1199,rows[governance.proposalAccount].space,rows[governance.vaultTransaction].space]) {
    rent[size] = await read('getMinimumBalanceForRentExemption',[size,{commitment:'finalized'}]);
  }
  const summary = {genesis,slot:batch.context.slot,epoch:String(epoch),timestamp:String(now.readBigInt64LE(32)),minimumExtensionFeature,images,programDataLamports:rows[programData].lamports,
    members,threshold:4,vault:governance.vault,index:String(ms.readBigUInt64LE(78)),
    total:pool.totalLamports.toString(),supply:pool.poolTokenSupply.toString(),rent};
  console.error(JSON.stringify(summary,null,2));
  const accounts = {};
  for (const address of new Set([...fixed,...Object.values(vault)])) {
    if (!rows[address] || rows[address].executable) continue;
    const {owner,lamports,data:[base64]} = rows[address];
    accounts[address] = {owner,lamports,base64};
  }
  process.stdout.write(JSON.stringify({summary,accounts}));
}
main().catch(e=>{console.error(e);process.exitCode=1;});
