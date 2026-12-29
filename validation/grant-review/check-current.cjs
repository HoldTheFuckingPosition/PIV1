'use strict';
// Run explicitly with node --test. Only the original Testnet reads use RPC.
// Negative controls mutate private copies in memory and never export raw rows.
const {test} = require('node:test');
const assert = require('node:assert/strict');
const {spawnSync} = require('node:child_process');
const {collect,inspect} = require('./observe-current.cjs');
const release = require('../../docs/evidence/piv1-direct-reserve/cycle.public.json');

test('reject another cluster before requesting accounts', async () => {
  await assert.rejects(collect(async method => {
    assert.equal(method,'getGenesisHash');
    return 'wrong-cluster';
  }),{status:'MISMATCH',field:'Testnet genesis'});
});

test('reject a stale finalized context before any fee reads', async () => {
  const values = {getGenesisHash:release.genesis,getLatestBlockhash:{context:{slot:481619302}},
    getMultipleAccounts:{context:{slot:481619301}}};
  await assert.rejects(collect(async method=>values[method]),{status:'STALE',field:'finalized bank'});
});

test('December bank is authenticated independently of the November checks', async () => {
  const snapshot = await collect();
  const result = inspect(snapshot);
  assert.equal(result.status,'OBSERVED');
  assert.equal(result.programs.PIV.bytes,916744);
  assert.equal(result.governance.index,4);
  assert.equal(result.launchReady,false);
  assert.equal(result.readOnly,true);
  assert.throws(()=>inspect({...snapshot,slot:snapshot.slot-1}),{status:'STALE',field:'Clock context'});
  const changed = (id,offset) => {
    const row = snapshot.rows[id], bytes = Buffer.from(row.data[0],'base64');
    bytes[offset] ^= 1;
    return {...snapshot,rows:{...snapshot.rows,[id]:{...row,data:[bytes.toString('base64'),'base64']}}};
  };
  assert.throws(()=>inspect(changed(release.programData,45)),{status:'MISMATCH',field:'PIV ELF'});
  assert.throws(()=>inspect(changed(release.governance.multisig,78)),{status:'MISMATCH',field:'governance index'});
  const id = release.custodyAddresses.stake_pool;
  assert.throws(()=>inspect({...snapshot,rows:{...snapshot.rows,[id]:null}}),{status:'MISSING',field:id});
});

test('historical tools still reject the December length and digest', () => {
  for (const [file,expected] of [
    ['observe-testnet.cjs',/916789 !== 891861/],
    ['capture-upgrade.cjs',/32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d/]
  ]) {
    const run = spawnSync(process.execPath,[require.resolve('./'+file)],{encoding:'utf8',timeout:60000});
    assert.equal(run.status,1,file);
    assert.equal(run.stdout.length,0,file);
    assert(expected.test(run.stderr),file+' did not reach the historical image check');
    if (file === 'capture-upgrade.cjs') assert(run.stderr.includes(release.installedElfSha256));
  }
});
