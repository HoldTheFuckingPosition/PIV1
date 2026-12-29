'use strict';
// Static review of an exact program image and public declarations. No RPC,
// secret material, signing, transport or representation of launch readiness.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const {createHash} = require('node:crypto');
const {PublicKey,SYSVAR_CLOCK_PUBKEY,SYSVAR_STAKE_HISTORY_PUBKEY,SYSVAR_RENT_PUBKEY} = require(require('../genesis-transport/transport.cjs').SDK);
const {IDS,parseManifest} = require('../../clients/cli/initializer-plan.cjs');
const {derived} = require('../../clients/cli/intake-plan.cjs');
const {HISTORICAL_MIGRATION_PROGRAM, verifySources} = require('../../clients/cli/hybrid-instructions.cjs');
const r = require('../../docs/evidence/piv1-direct-reserve/cycle.public.json');
const {governance:g, custodyAddresses:v} = r;
const image = {sha256:'927668926b0fd11443d3b48f784eeb3d4910f04fec5cd2252e62e241a8b2f97b',
  bytes:916744, features:['default'], directLimitBps:100, configVersion:2, idleVersion:3};
const d33 = 'CseQKCWvi4EA2o3oa11Age4p4xKWSLuzjWCzitASrPJu';
const key = k => new PublicKey(k);
const bytes = k => key(k).toBuffer();
const pda = (owner,...seeds) => PublicKey.findProgramAddressSync(seeds,key(owner))[0].toBase58();
const reserve = pda(d33,Buffer.from('sol-vault'));
assert.equal(reserve,'33S4fefxDJ9Bz6KmHns37uvwcWSPQnsEyopAZ6YtJpdo');
const payer = '4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna';
const previousPayer = '5PBQruUvUg9DrMJ1onM8iM2BXxPcqjRZYmfY9Gbb6DnP';
const marker = Buffer.from('multisig');

function template(profile) {
  assert(['testnet','production-offline'].includes(profile));
  const test = profile === 'testnet';
  return structuredClone({
    schema:'piv1-release-1', profile, image, ids:IDS,
    genesis:test ? r.genesis : '5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d',
    program:test ? r.program : null, programData:test ? r.programData : null,
    feePayer:test ? payer : null,
    htfp:test ? v.htfp_recipient : reserve, teamOwner:test ? v.team_owner_recipient : null,
    governance:{
      threshold:4, timelockSeconds:0, permissions:[7,7,7,7,7,7], vaultIndex:0,
      multisig:test ? g.multisig : null, upgradeAuthority:test ? g.vault : null,
      createKey:test ? g.members[0] : null, members:test ? g.members : Array(6).fill(null),
    },
    poolAccounts:{validatorList:test ? v.validator_list : null, reserve:test ? v.reserve_stake : null,
      managerFee:test ? v.manager_fee_account : null, referrer:test ? v.referrer_token_account : null},
    dependencySha256:Object.fromEntries(Object.values(r.dependencyPrograms)
      .map(d=>[d.program,test ? d.elfSha256 : null])),
  });
}

// Bind every constant and allow only the explicitly unfilled template slots.
function match(expected,value) {
  if (expected === null) return assert.equal(typeof value,'string');
  if (typeof expected !== 'object') return assert.equal(value,expected);
  assert(value && typeof value === 'object' && Array.isArray(expected) === Array.isArray(value));
  assert.deepEqual(Object.keys(value).sort(),Object.keys(expected).sort());
  for (const [k,v] of Object.entries(expected)) match(v,value[k]);
}
function validate(profile,m) {
  match(template(profile),m);
  const {program,programData,feePayer,teamOwner,htfp,governance:q,poolAccounts:p} = m;
  const {multisig,upgradeAuthority,createKey,members} = q;
  for (const hash of Object.values(m.dependencySha256)) assert(/^[a-f0-9]{64}$/.test(hash) && !/^0+$/.test(hash));
  const roles = [program,programData,feePayer,teamOwner,htfp,multisig,upgradeAuthority,...members];
  if (!members.includes(createKey)) roles.push(createKey);
  roles.push(p.validatorList,p.reserve,p.managerFee);
  if (p.referrer !== p.managerFee) roles.push(p.referrer);
  if (profile === 'production-offline') {
    const excluded = new Set([r.program,r.programData,HISTORICAL_MIGRATION_PROGRAM,
      g.multisig,g.vault,payer,previousPayer,...g.members,...Object.keys(r.scopeAndActualBudget.protectedPublicAccountSnapshots),
      ...Object.values(derived(r.program)),v.team_owner_recipient,v.htfp_recipient]);
    assert(roles.every(k=>!excluded.has(k)), 'Testnet identity in production inputs');
  }
  for (const k of roles) assert.equal(key(k).toBase58(),k);
  for (const k of [feePayer,createKey,...members]) assert(PublicKey.isOnCurve(k));
  for (let i=1;i<members.length;i++) assert(Buffer.compare(bytes(members[i-1]),bytes(members[i]))<0,
    'expected six members in Squads byte order');
  assert.equal(programData,pda(IDS.loader,bytes(program)));
  assert.equal(multisig,pda(IDS.squads,marker,marker,bytes(createKey)));
  assert.equal(upgradeAuthority,pda(IDS.squads,marker,bytes(multisig),Buffer.from('vault'),Buffer.of(0)));
  const custody = derived(program);
  const rewards = members.map((k,i)=>pda(program,Buffer.from('guardian-reward'),bytes(k),Buffer.alloc(8),Buffer.of(i)));
  const sysvars = [SYSVAR_CLOCK_PUBKEY,SYSVAR_STAKE_HISTORY_PUBKEY,SYSVAR_RENT_PUBKEY];
  const withdraw = pda(IDS.poolProgram,bytes(IDS.pool),Buffer.from('withdraw'));
  const all = [...roles,...Object.values(custody),...rewards,d33,...Object.values(IDS),withdraw,
    ...sysvars.map(k=>k.toBase58()),...Object.values(r.dependencyPrograms).map(d=>d.programData)];
  assert.equal(new Set(all).size,all.length,'role alias');
  return {status:'STATIC_INPUTS_ONLY',profile,authenticated:false,launchReady:false,custody,rewards};
}
function checkImage(elf) {
  assert.equal(elf.length,image.bytes);
  assert.equal(createHash('sha256').update(elf).digest('hex'),image.sha256);
}
module.exports = {template,validate,checkImage};
if (require.main === module) {
  try {
    const args = process.argv.slice(2);
    if (args[0]==='--template' && args.length===2) {
      console.log(JSON.stringify(template(args[1]),null,2));
    } else {
      const [profile,path,manifest] = args;
      assert((profile==='testnet' && args.length===2) || (profile==='production-offline' && args.length===3));
      verifySources('release');
      checkImage(fs.readFileSync(path));
      const m = manifest ? parseManifest(fs.readFileSync(manifest,'utf8')) : template(profile);
      console.log(JSON.stringify({...validate(profile,m),image,program:m.program,htfp:m.htfp},null,2));
    }
  } catch {
    console.error('Rejected release. Expected --template PROFILE, testnet ELF, or production-offline ELF PUBLIC_MANIFEST.json. Check the source, image and all bindings.');
    process.exitCode = 1;
  }
}
