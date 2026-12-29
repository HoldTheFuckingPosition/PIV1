'use strict';

// Unsigned Testnet instructions, including the recorded V1-to-V2 round migration.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {createHash} = require('node:crypto');
const distribution = require('./distribution-plan.cjs');
const initializer = require('./initializer-plan.cjs');
const intake = require('./intake-plan.cjs');
const state = require('./state-inspect.cjs');
const {budgets} = require('../../validation/rent-v2-client/intake-plan-v2.cjs');
const {PublicKey, TransactionInstruction, SYSVAR_STAKE_HISTORY_PUBKEY} =
  require(require('../../validation/genesis-transport/transport.cjs').SDK);

const PROGRAM = 'FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR';
const HISTORICAL_MIGRATION_PROGRAM = 'GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux';
const SOURCE_PINS = Object.freeze({
  "programs/piv1/Cargo.toml": "bc4a38188a78f93b1ff49de71bdbd13965e0e7a8da323838f38f7e1c5eadf8ba",
  "programs/piv1/src/lib.rs": "dc3a7d52eb2d24274db707660c7e7d0b221a750d009e35db180bab4aedf1310f",
  "programs/piv1/src/distribution_preparation_execution.rs": "698e299d402dae401735b92572283d427d2ac83f9c0d6897f4c8e0a4722fdace",
  "programs/piv1/src/integrations/mod.rs": "ab9dc9dc36c717b9dd9769b736e9c8eccd7f9d96d52a83926fa09b17e23effa8",
  "programs/piv1/src/integrations/reserve_withdrawal.rs": "15bfb85de68142b715f99f1ac5dfc5795de17fbe12dc7756d589ce201a5da2b7",
  "programs/piv1/src/integrations/liquidity.rs": "93257be81c8cbaa998b6f4da9e75d39db92a5563d6ea0272b77270e05a032a7f",
  "programs/piv1/src/integrations/jito_identity.rs": "0dba585d0454af35ce9c087cfaa260b384e9d3f3396413282641d9ca087354d3",
  "programs/piv1/src/integrations/jito_withdrawal_preparation.rs": "7ec68cddba544a141bf53ea675c0b2ae6ca73a81813397bc108c66d51abe106f",
  "programs/piv1/src/round_migration.rs": "bef9e14d87ff0aa4588f38b624a52ad19689123b581076a2dcfab4020e231ac1",
  "programs/piv1/src/instruction_boundary.rs": "34555036188b4a46ba6bd7939e8f1132c5202a780f4484a829a0a8cb84049773",
  "programs/piv1/src/errors.rs": "ecc2c96e03bfd3b3dfe50fbceb92a76c1a2309d4a8f02fc280ee34dd1ceccbf4",
  "programs/piv1/src/instruction_errors.rs": "cd157310818d4f954da8c27c6ec6387e649410f8e15615686f6ca31f88c16259",
  "programs/piv1/src/events.rs": "278691ceeb35542ebb021d9cc004e4ce64741be24fa8ddc34dbfc3d10b7d50fa",
  "programs/piv1/src/state/distribution.rs": "1ffa35692d621e7eb0b50fed4a35344e39fdfa94604e4deecfd5e76b5e25db84",
  "programs/piv1/src/state/transitions.rs": "36af5118f03dc12b4e4e43263d73915eae4d7bb3865a366d9172bca324b2dd07",
  "programs/piv1/src/state/reconciliation.rs": "491134743839a761fc0a71b52a8c97c74d9a6623e94c6c837179208c502bc7f8",
  "programs/piv1/src/state_persistence.rs": "ea5a03c7ae154ee0a6c580b6fc7ac84cfccad34bfe3bee83a1b350ebce3f8cc1",
  "programs/piv1/src/accounts.rs": "4000edd9b1b5d39953fec73b2505c7324dfe7915574f0e7a47429f1a80c6ef76",
  "programs/piv1/src/pending_accounts.rs": "667509fad85073429037e37562da88ec43910706ec8dbc34fb9a97fe82e6bf39",
  "programs/piv1/src/withdrawal_leg_execution.rs": "55335dd7bcd25b93409c3d3198d115aa4f6ffaa02eedea0f906a2fefd2a91f7c",
  "clients/cli/state-inspect.cjs": "b0e0f16845e13854078449cfaaef47aff97a8228f57b3c2724c453e93189e875",
  "clients/cli/distribution-plan.cjs": "cc6994f8dac0e5eadd2c299a3b7ef8b6a02256b627aad37a0bcd83b7ee6fc9c6",
  "clients/cli/intake-plan.cjs": "ae4bb850ca4a9c8432830a6d0e60f5398fb895f3b137ff428120dec6568b253c",
  "clients/cli/initializer-plan.cjs": "92c13a4205f4557c74f55b03ee2dfea458592938228a7a959f5a2baf35bbeb83",
  "validation/rent-v2-client/intake-plan-v2.cjs": "fa44c565467db8495795ca16cbe172312db3aafcd31263c4db15f0d1a3a68cc5"
});
const PREPARATION_FIELDS = ['cluster', 'currentGuardians', 'programId', 'protocol'];
const TRANSPORT_FIELDS = ['feePayer', 'resources', 'transport'];

function fields(input, expected) {
  assert.deepEqual(Object.keys(input).sort(), [...expected].sort(), 'unexpected or missing fields');
}

function validated(input) {
  assert.equal(input.cluster, 'testnet');
  assert.equal(input.programId, PROGRAM);
  const manifest = structuredClone(distribution.TEMPLATE);
  Object.assign(manifest, input, {action: 'prepare-liquid'});
  const result = distribution.validateManifest(manifest);
  const incomplete = result.missing.filter(name => !TRANSPORT_FIELDS.includes(name.split('.')[0]));
  assert.deepEqual(incomplete, [], 'complete protocol and guardian declarations required');
  return result;
}

function buildPreparation({manifest, derived}) {
  const roles = distribution.nativeRoles(manifest, derived);
  const ids = distribution.IDS;
  const [withdrawAuthority] = PublicKey.findProgramAddressSync(
    [new PublicKey(ids.pool).toBuffer(), Buffer.from('withdraw')], new PublicKey(ids.poolProgram));
  const writable = new Set(['principal_token', 'mint', 'pool', 'reserve', 'manager_fee']);
  for (const role of roles) {
    if (writable.has(role.role)) role.writable = true;
  }
  for (const [role, address] of [
    ['withdraw_authority', withdrawAuthority.toBase58()],
    ['stake_history', SYSVAR_STAKE_HISTORY_PUBKEY.toBase58()],
    ['stake_program', ids.stake],
  ]) {
    roles.push({role, address, signer: false, writable: false});
  }
  assert.equal(new Set(roles.map(role => role.address)).size, roles.length, 'account alias');
  assert(!roles.some(role => role.address === manifest.feePayer), 'fee payer aliases instruction account');
  const instruction = new TransactionInstruction({
    programId: new PublicKey(PROGRAM),
    keys: roles.map(role => ({pubkey: new PublicKey(role.address), isWritable: role.writable, isSigner: false})),
    data: Buffer.concat([Buffer.from('PIV1RS01'), Buffer.from([1])]),
  });
  return {instruction, roles, status: 'UNSIGNED_INSTRUCTION_ONLY'};
}

function prepareInstruction(input) {
  fields(input, PREPARATION_FIELDS);
  return buildPreparation(validated(input));
}

function planPreparation(input) {
  fields(input, [...PREPARATION_FIELDS, ...TRANSPORT_FIELDS]);
  const checked = validated(input);
  assert.deepEqual(checked.missing, [], 'complete transport and resource declarations required');
  const {instruction, roles} = buildPreparation(checked);
  const {manifest} = checked;
  const packet = initializer.packet({m: manifest}, 'prepare-direct-reserve', [...budgets(manifest.resources), instruction]);
  assert.deepEqual(packet.requiredSigners, [manifest.feePayer]);
  return {status: 'OFFLINE_PLAN_ONLY', programId: PROGRAM, roles, requestedResources: manifest.resources, packet};
}

function migrationInstruction(input) {
  fields(input, ['cluster', 'programId']);
  assert.equal(input.cluster, 'testnet');
  assert.equal(input.programId, HISTORICAL_MIGRATION_PROGRAM);
  const d = intake.derived(input.programId);
  const names = ['config', 'active_distribution', 'pending_sol', 'principal_sol', 'operational_sol',
    'distribution_escrow', 'kif_sol', 'principal_token', 'pending_token'];
  const keys = names.map((name, i) => ({pubkey: new PublicKey(d[name]), isSigner: false, isWritable: i === 1 || i === 4}));
  keys.push({pubkey: new PublicKey(distribution.IDS.system), isSigner: false, isWritable: false});
  return new TransactionInstruction({programId: new PublicKey(input.programId), keys, data: Buffer.from('PIV1MR02\x01', 'binary')});
}

// Separate whole profiles. Keep the November client and its default CLI
// restricted to the archived source set, including all historical digests.
const ROUNDING_V3_PINS = Object.freeze({
  ...SOURCE_PINS,
  "programs/piv1/src/events.rs": "fbe00af05126a6fd09aa8829c9863b0dc487b397b76f2bd8bde6ef17ffd29582",
  "programs/piv1/src/genesis_model.rs": "0e3d4650d5f78fb9c2f920665f7b6cf329c53acad8513b4993c942ac558cafee",
  "programs/piv1/src/initial_bootstrap_execution.rs": "ef6d282ae9e7d12f289cb77dce8ae87a5cfec63cee75c994adc6de90f21f060e",
  "programs/piv1/src/instruction_boundary.rs": "a86526651cc4aa4ea5eceddbca41b529b4b72ffafe3625228542bf4ca2b56662",
  "programs/piv1/src/instructions/stake_pending_sol.rs": "f11b3a4c5bbe817634b510a28e9a66c4d26574fc4510f8d3f08dd2855d4b0ea2",
  "programs/piv1/src/principal_deposit_execution.rs": "a4c9e407d2cdea12c5dbc02361e7d55128ff06c8e9e53f2d5b413bf1597c4aac",
  "programs/piv1/src/state/distribution.rs": "0ffeadb8dbfbe30ee068cdc863ef364a8d25b8926c3bf72e69735b7cc0e74ac6",
  "programs/piv1/src/state/principal_deposit.rs": "e90d9446717aaa9e012d0cf1b5d1d2aad9cbeb93b65f17de783c6c75841a5d45",
});

const RELEASE_PINS = Object.freeze({
  ...ROUNDING_V3_PINS,
  "programs/piv1/Cargo.toml": "751aba3ed25f8183f52517675622b0674d1a05f179262e32a6845cce67e6a124",
  "programs/piv1/src/lib.rs": "d80fea64908909c8c819e306b0e594be034d5285e8a8af71fa3a001146c86ac8",
  "programs/piv1/src/distribution_preparation_execution.rs": "57c9eed6050cf4665445000befb2a9fe4dea528e70b3dbfe5891530dc87b4ece",
  "programs/piv1/src/integrations/reserve_withdrawal.rs": "164fa9d68eb1ee0335b379d54b2bdf9747f1e2566d1ee1cc29e2c1a766c76323",
  "programs/piv1/src/recovery_execution.rs": "4990a7741dd06dfb205bf5e178daa166410443439af656b992400031d58bff1a",
  "programs/piv1/src/withdrawal_finalization_execution.rs": "1a0663d9591dca620a8e6ecf5c18fdf40b04696835d4d2399ad027b36e758fb6",
  "programs/piv1/src/instructions/prepare_distribution.rs": "cd8560e7de24432223e2cf76bee331c3206c5c212d9e920c9747beb938fc6e91",
  "programs/piv1/src/instructions/settle_distribution.rs": "b4b6e04ec3c64097ba3d82528623af968874539eddde6994f85a0153dfd76dc2",
  "programs/piv1/src/instructions/integrate_pending.rs": "863eb5fa77e6874d3c27fdd0a2f224b76d038d19dbac2ba4a56c6f0d172e82be",
  "programs/piv1/src/instructions/initialize.rs": "718cb1cb92a01101ab25660a2d6155ab1051d207be06079e20d85940422aafe5",
  "programs/piv1/src/genesis_allocation.rs": "d7878a592ad670396a9158e7cd5c1edc31f390302af373ac16d8cf69b56e968e",
  "programs/piv1/src/squads_execution.rs": "589252b8357d76e9af61d4f4aaed7e7d54692db63bddd98ea807cee6357321fd",
  "programs/piv1/src/squads_accounts.rs": "b5ccacf047d86666eadaf568019ac2df7318fb954d62ae87866ba284324e518b",
  "clients/cli/principal-placement.cjs": "b132582e8fad54f8b7439202efd2847accd258db3868ffeea81627bc6eedd989",
  "clients/cli/fresh-genesis.cjs": "2cdd6c5ad6a230beaa50ebe817378a77e96f0b30ae1abffe344ae3e4a21acf80",
  "spikes/task-0.4-jito/package-lock.json": "a47e4310aa29ffb2ec0943626616bfefb0f0b8d7408090b360018b7e5e215e89",
  "docs/evidence/piv1-direct-reserve/cycle.public.json": "20003e83dc53e906a1972b72060d7e4c74730f01f24dda9fb8c2b1206efe8644",
});

function verifySources(profile = 'november') {
  const sources = {november:SOURCE_PINS, 'rounding-v3':ROUNDING_V3_PINS, release:RELEASE_PINS};
  assert(typeof profile === 'string' && Object.hasOwn(sources,profile), 'unknown source profile');
  const pins = sources[profile];
  assert(Object.keys(pins).length > 0, 'unbound source');
  for (const [file, expected] of Object.entries(pins)) {
    const bytes = fs.readFileSync(path.resolve(__dirname, '../..', file));
    assert.equal(createHash('sha256').update(bytes).digest('hex'), expected, `source binding: ${file}`);
  }
  return pins;
}

// The release CLI is restricted to the existing Testnet installation.
// This verifies static declarations, never live state or signing authority.
function planRelease(input) {
  verifySources('release');
  const {program,governance,custodyAddresses:v} = require('../../docs/evidence/piv1-direct-reserve/cycle.public.json');
  assert.equal(input.programId,program);
  assert.deepEqual(input.protocol,{validatorList:v.validator_list,reserve:v.reserve_stake,
    managerFee:v.manager_fee_account,referrer:v.referrer_token_account},'Testnet pool accounts');
  assert.deepEqual(input.currentGuardians,{registryRevision:'0',guardianKeys:governance.members},'Testnet guardians');
  assert(![governance.vault,...Object.values(v)].includes(input.feePayer),'protected payer');
  return planPreparation(input);
}

module.exports = {PROGRAM, HISTORICAL_MIGRATION_PROGRAM, SOURCE_PINS, prepareInstruction, planPreparation, planRelease,
  migrationInstruction, decodeDistribution: state.decodeDistribution, verifySources};

if (require.main === module) {
  try {
    const args = process.argv.slice(2);
    const profile = args[0] === '--profile' ? args.splice(0,2)[1] : 'november';
    assert(args.length === 2 && args[0] === '--manifest', 'expected [--profile <name>] --manifest <public JSON file>');
    const stat = fs.statSync(args[1]);
    assert(stat.isFile() && stat.size <= 65536, 'expected bounded manifest file');
    const bytes = fs.readFileSync(args[1]);
    assert(bytes.length <= 65536);
    if (profile !== 'release') verifySources(profile);
    const plan = profile === 'release' ? planRelease : planPreparation;
    process.stdout.write(JSON.stringify(plan(initializer.parseManifest(bytes.toString('utf8'))), null, 2) + '\n');
  } catch (error) {
    process.stderr.write(error.message + '\n');
    process.exitCode = 1;
  }
}
