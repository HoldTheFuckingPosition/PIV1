'use strict';
// December 28 pre-upgrade input only. Write the private Bank fixture to a
// new file, never to the terminal or Git. Inspect the same finalized bank
// including its Clock, dependency images, registry and all reward accounts.
const assert = require('node:assert/strict');
const {writeFileSync} = require('node:fs');
const {createHash} = require('node:crypto');
const {collect,inspect} = require('./observe-current.cjs');
const release = require('../../docs/evidence/piv1-direct-reserve/cycle.public.json');
const {program,programData,governance:g,custodyAddresses:v} = release;
const hash = data => createHash('sha256').update(data).digest('hex');

function capture(batch,output) {
  const view = inspect(batch,'december');
  const {rows,rents:rent,slot,genesis} = batch;
  assert.equal(view.status,'OBSERVED');
  assert.equal(view.vault.phase,'Idle');
  assert.equal(view.vault.paused,false);
  assert.equal(view.governance.index,4);
  assert.equal(view.programs.PIV.sha256,'32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d');
  assert.equal(view.programs.PIV.bytes,916744);
  assert.equal(String(view.programs.PIV.slot),'481619232');
  const bytes = id => Buffer.from(rows[id].data[0],'base64');
  const timestamp = String(bytes('SysvarC1ock11111111111111111111111111111111').readBigInt64LE(32));
  const images = Object.fromEntries(Object.entries(view.programs).map(([name,d]) =>
    [name,{digest:d.sha256,capacity:d.bytes,slot:String(d.slot)}]));
  const summary = {genesis,slot,epoch:String(view.epoch),timestamp,images,rent,
    programLamports:rows[program].lamports,programDataLamports:rows[programData].lamports,
    multisig:g.multisig,index:view.governance.index,vault:g.vault,
    solFeeNumerator:String(view.pool.solFee.numerator),solFeeDenominator:String(view.pool.solFee.denominator)};
  const row = id => {
    const {owner,lamports,executable,data:[base64]} = rows[id];
    assert(!executable && Number.isSafeInteger(lamports) && lamports>0);
    return {owner,lamports,base64};
  };
  const accounts = {};
  const protectedIds = Object.keys(release.scopeAndActualBudget.protectedPublicAccountSnapshots);
  for (const id of new Set([...protectedIds,...Object.values(v)])) {
    if (id===v.stake_pool_program || (id===v.piv_authority && rows[id]===null)) continue;
    accounts[id] = row(id);
  }
  if (rows[g.vault] !== null) {
    const vault = row(g.vault);
    assert.equal(vault.owner,'11111111111111111111111111111111');
    assert.equal(vault.base64,'');
    accounts[g.vault] = vault;
  }
  const fixture = JSON.stringify({summary,accounts,multisig:row(g.multisig),
    legacyElfBase64:bytes(programData).subarray(45).toString('base64')});
  writeFileSync(output,fixture,{flag:'wx',mode:0o600});
  return {slot,genesis,images,accounts:Object.keys(accounts).length,sha256:hash(fixture)};
}
module.exports = {capture};
if (require.main===module) {
  if (process.argv.length!==3) throw new Error('Supply a new private snapshot path');
  collect(undefined,'december').then(batch=>console.log(JSON.stringify(capture(batch,process.argv[2]))))
    .catch(e=>{console.error(e.field||e.code||'December capture failed');process.exitCode=1;});
}
