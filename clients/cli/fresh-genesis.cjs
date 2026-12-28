'use strict';

// Local setup only. The IN02 wire and Squads account order are unchanged.
// Keep the source-bound historical planner and its V1 size report intact.
const assert = require('node:assert/strict');
const initializer = require('./initializer-plan.cjs');
const {PROGRAM, HISTORICAL_MIGRATION_PROGRAM} = require('./hybrid-instructions.cjs');
const layout = require('../../validation/rent-v2-client/state-inspect-v2.cjs');

const CONFIG_BYTES = 1014, ROUND_BYTES = 1199;
function planFreshGenesis(input, rentBySize) {
  assert(![PROGRAM, HISTORICAL_MIGRATION_PROGRAM].includes(input.programId), 'existing Testnet installation');
  const {plan} = initializer.planManifest(input);
  assert(plan, 'complete fresh initializer manifest required');
  const sizes = plan.accountSizes.pivTargets;
  assert.equal(sizes.length, 16);
  assert.equal(sizes[0], CONFIG_BYTES);
  assert.equal(plan.native.roles[8].role, 'distribution');
  sizes[1] = ROUND_BYTES;
  // Gross target rent for zero prefunding. The program checks actual balances
  // and always charges the full storage basis for the five SOL vaults.
  const rent = sizes.map(size => {
    const value = rentBySize[size];
    assert(typeof value === 'string' && /^[1-9][0-9]{0,19}$/.test(value), 'missing or invalid rent minimum');
    return BigInt(value);
  });
  const total = rent.reduce((sum, n) => sum + n, 0n);
  assert(total < 1n << 64n, 'rent overflow');
  return {status: 'LOCAL_FRESH_GENESIS_ONLY', configVersion: 2, distributionVersion: 3,
    targetRentLamports: rent.map(String), grossTargetRentLamports: String(total), plan};
}

// Layout and stored fields only. Runtime ownership, funding and authorization
// are verified separately by the Bank.
function decodeFreshRound(programId, bytes) {
  const decoded = layout.decodeDistribution(bytes);
  const target = layout.deriveTopology(programId).active_distribution;
  assert.equal(decoded.layout.allocationBytes, ROUND_BYTES);
  assert.equal(decoded.value.version, 3);
  assert.equal(decoded.value.bump, target.bump);
  // From lifecycle through the last receipt, all flags, fields, option tags
  // and unused space must be zero at genesis. The decoder checks initialized.
  assert(!bytes.subarray(11).some(Boolean), 'expected a fresh Idle distribution');
  return decoded;
}

module.exports = {planFreshGenesis, decodeFreshRound};
