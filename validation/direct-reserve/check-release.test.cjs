'use strict';
const assert = require('node:assert/strict');
const test = require('node:test');
const {createHash} = require('node:crypto');
const {PublicKey} = require(require('../genesis-transport/transport.cjs').SDK);
const {template,validate,checkImage} = require('./check-release.cjs');
const profile = 'production-offline';

// Public test vectors only. No private material or network interactions.
function fixture() {
  const m = template(profile);
  const digest = s=>createHash('sha256').update('PIV1 local declaration '+s).digest();
  let i = 0;
  function point() {
    while (true) {
      const raw = digest(String(i++));
      if (PublicKey.isOnCurve(raw)) return new PublicKey(raw).toBase58();
    }
  }
  const bytes = k=>new PublicKey(k).toBuffer();
  const pda = (owner,...seeds)=>PublicKey.findProgramAddressSync(seeds,new PublicKey(owner))[0].toBase58();
  m.program = point();
  m.programData = pda(m.ids.loader,bytes(m.program));
  m.feePayer = point();
  m.teamOwner = point();
  const g = m.governance;
  g.members = Array.from({length:6},point).sort((a,b)=>Buffer.compare(bytes(a),bytes(b)));
  g.createKey = point();
  const prefix = Buffer.from('multisig');
  g.multisig = pda(m.ids.squads,prefix,prefix,bytes(g.createKey));
  g.upgradeAuthority = pda(m.ids.squads,prefix,bytes(g.multisig),Buffer.from('vault'),Buffer.of(0));
  for (const k of Object.keys(m.poolAccounts)) m.poolAccounts[k] = point();
  for (const k of Object.keys(m.dependencySha256)) m.dependencySha256[k] = digest(k).toString('hex');
  return m;
}
test('Testnet is bound to the existing public recipients and authority',()=>{
  const m = template('testnet');
  assert.equal(validate('testnet',m).launchReady,false);
  m.htfp = template(profile).htfp;
  assert.throws(()=>validate('testnet',m));
});
test('offline D33 derivation and complete static declarations cannot authorize launch',()=>{
  assert.equal(template(profile).htfp,'33S4fefxDJ9Bz6KmHns37uvwcWSPQnsEyopAZ6YtJpdo');
  assert.throws(()=>validate(profile,template(profile)));
  const m = fixture();
  const report = validate(profile,m);
  assert.equal(report.launchReady,false);
  assert.equal(report.authenticated,false);
  assert.equal(report.rewards.length,6);
  m.poolAccounts.referrer = m.poolAccounts.managerFee;
  validate(profile,m);
});
test('reject mixed, legacy, aliased or incomplete public inputs',()=>{
  const t = template('testnet');
  assert.throws(()=>template('default'));
  assert.throws(()=>validate(profile,t));
  assert.throws(()=>checkImage(Buffer.alloc(t.image.bytes)));
  for (const mutate of [
    m=>m.genesis=t.genesis, m=>m.htfp=t.htfp, m=>m.feePayer=t.feePayer,
    m=>m.feePayer='5PBQruUvUg9DrMJ1onM8iM2BXxPcqjRZYmfY9Gbb6DnP',
    m=>m.teamOwner='SysvarC1ock11111111111111111111111111111111',
    m=>m.teamOwner='SysvarStakeHistory1111111111111111111111111',
    m=>m.teamOwner=PublicKey.findProgramAddressSync([new PublicKey(m.ids.pool).toBuffer(),
      Buffer.from('withdraw')],new PublicKey(m.ids.poolProgram))[0].toBase58(),
    m=>m.programData=t.programData, m=>m.teamOwner=m.feePayer, m=>m.image.directLimitBps=15,
    m=>m.image.features.push('testnet-initial-principal-rounding'), m=>m.image.idleVersion=2,
    m=>m.governance.members[0]=m.governance.members[1], m=>m.governance.threshold=3,
    m=>m.governance.permissions[0]=1, m=>m.governance.multisig=m.programData,
    m=>m.governance.upgradeAuthority=m.programData, m=>m.governance.vaultIndex=1,
    m=>m.governance.timelockSeconds=1, m=>m.governance.members.pop(),
    m=>m.poolAccounts.reserve=m.poolAccounts.managerFee, m=>m.ids.mint=m.program,
    m=>delete m.dependencySha256[m.ids.squads], m=>m.launchReady=true, m=>m.rpc=''
  ]) {
    const m = fixture();
    mutate(m);
    assert.throws(()=>validate(profile,m),String(mutate));
  }
});
