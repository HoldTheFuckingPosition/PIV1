'use strict';
// Run explicitly with node --test. Only the original Testnet reads use RPC.
// Negative controls mutate private copies in memory and never export raw rows.
const {test} = require('node:test');
const assert = require('node:assert/strict');
const {spawnSync} = require('node:child_process');
const {CURRENT,deployments,collect,inspect} = require('./observe-current.cjs');
const pin = deployments[CURRENT];
const release = require('../../docs/evidence/piv1-direct-reserve/cycle.public.json');

test('reject another cluster before requesting accounts', async () => {
  await assert.rejects(collect(async method => {
    assert.equal(method,'getGenesisHash');
    return 'wrong-cluster';
  }),{status:'MISMATCH',field:'Testnet genesis'});
});

test('reject a stale finalized context before any fee reads', async () => {
  const values = {getGenesisHash:release.genesis,getLatestBlockhash:{context:{slot:pin.slot+2}},
    getMultipleAccounts:{context:{slot:pin.slot+1}}};
  await assert.rejects(collect(async method=>values[method]),{status:'STALE',field:'finalized bank'});
});

test('no caller-selected digest, profile or approval record',async () => {
  for (const profile of [pin.sha256,{},'default','__proto__']) {
    await assert.rejects(collect(()=>assert.fail('unexpected RPC'),profile),{status:'MISMATCH',field:'deployment profile'});
    assert.throws(()=>inspect({},profile),{status:'MISMATCH',field:'deployment profile'});
  }
});

test('one finalized bank authenticates the exact image and its executed 4-of-6 upgrade', async () => {
  const snapshot = await collect();
  const result = inspect(snapshot);
  assert.equal(result.status,'OBSERVED');
  assert.equal(result.programs.PIV.bytes,pin.bytes);
  assert.equal(result.programs.PIV.sha256,pin.sha256);
  assert.equal(result.programs.PIV.slot,BigInt(pin.slot));
  assert.equal(result.governance.index,pin.index);
  assert.equal(result.governance.approvals.length,4);
  assert.equal(result.governance.independentCustody,'UNVERIFIED');
  assert.equal(result.directLimitBps,CURRENT === 'release' ? 100n : 15n);
  assert.deepEqual(result.limits,result.gates[CURRENT]);
  for (const name of Object.keys(deployments)) {
    if (name !== CURRENT) assert.throws(()=>inspect(snapshot,name),{status:'MISMATCH'});
  }
  assert.equal(result.launchReady,false);
  assert.equal(result.readOnly,true);
  assert.throws(()=>inspect({...snapshot,slot:snapshot.slot-1}),{status:'STALE',field:'Clock context'});
  const changed = (id,offset) => {
    const row = snapshot.rows[id], bytes = Buffer.from(row.data[0],'base64');
    bytes[offset] ^= 1;
    return {...snapshot,rows:{...snapshot.rows,[id]:{...row,data:[bytes.toString('base64'),'base64']}}};
  };
  const {programData,governance:g} = release;
  for (const [id,offset,field] of [
    [programData,45,'PIV ELF'],[programData,4,'deployment slot'],[programData,13,'upgrade authority'],
    [g.multisig,78,'governance index'],[g.multisig,72,'threshold'],[g.multisig,74,'timelock'],
    [g.multisig,100,'member'],[result.governance.proposal,62,'executed proposal'],
    [result.governance.transaction,72,'Vault transaction']]) {
    assert.throws(()=>inspect(changed(id,offset)),{status:'MISMATCH',field});
  }
  const row = snapshot.rows[programData];
  const body = Buffer.from(row.data[0],'base64');
  const extra = {...row,space:row.space+1,data:[Buffer.concat([body,Buffer.alloc(1)]).toString('base64'),'base64']};
  assert.throws(()=>inspect({...snapshot,rows:{...snapshot.rows,[programData]:extra}}),
    {status:'MISMATCH',field:'PIV length'});
  const id = release.custodyAddresses.stake_pool;
  assert.throws(()=>inspect({...snapshot,rows:{...snapshot.rows,[id]:null}}),{status:'MISSING',field:id});
  // Both November tools hash or size the entire loader capacity.
  for (const [file,expected] of [
    ['observe-testnet.cjs',String(pin.bytes+45)+' !== 891861'],
    ['capture-upgrade.cjs',pin.sha256]
  ]) {
    const run = spawnSync(process.execPath,[require.resolve('./'+file)],{encoding:'utf8',timeout:60000});
    assert.equal(run.status,1,file);
    assert.equal(run.stdout.length,0,file);
    assert(run.stderr.includes(expected),file+' did not reach the historical image check');
    if (file === 'capture-upgrade.cjs') assert(run.stderr.includes(release.installedElfSha256));
  }
});
