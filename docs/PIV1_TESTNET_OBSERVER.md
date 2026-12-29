# December Testnet observation and local qualification

## Watch once

From the repository root, install the pinned SDK once with `npm ci --prefix spikes/task-0.4-jito --ignore-scripts`. Then run

```bash
node validation/grant-review/observe-current.cjs
```

The [observer](../validation/grant-review/observe-current.cjs) reads one finalized Testnet bank including Clock. It verifies the [28 December 2026 installation](PIV1_ROUNDING_AND_INITIALIZATION.md), dependencies, Squads index 4, executed proposal, Vault 0, membership, custody, KIF, recipients and pool. Fee and rent estimates are separate RPC reads. The fee sample is an unsigned empty message. There is no wallet, submission or polling.

Use the reported slot and UTC time. Amounts are lamports or raw JitoSOL units. Native vault amounts exclude each recorded technical reserve. `OBSERVED` identifies an authenticated snapshot. Check `limits` and `nextAction` even on success. A stale pool or clock, absent input, transport failure, custody discrepancy or identity mismatch returns a nonzero exit. Refresh after any change. Never substitute an RPC digest for a release pin. Both November 30 tools (`observe-testnet.cjs` and `capture-upgrade.cjs`) intentionally refuse this image.

Ten days after successful preparation is the earliest cadence boundary. The 24-hour cooldown limits another authenticated technical insufficiency record. A viable preparation still needs fresh yield, Idle, unpaused custody and a feasible route. There is no guaranteed execution date.

## Funding decision

Run `node validation/grant-review/route-cost.cjs` offline for integer quotes, constraints and the blocked launch preflight. Compare the [dispatcher](../programs/piv1/src/instruction_boundary.rs), [preparation gates](../programs/piv1/src/distribution_preparation_execution.rs) and [Bank calls](../validation/genesis-bank-runtime/tests/readiness_routes.rs). The shortfall is outgoing less eligible pending SOL and prior yield, floored at zero.

| Shortfall in lamports | December Testnet | Default V3 |
| --- | --- | --- |
| 0 | Liquid PD01 | Liquid PD01 |
| 1 through 1,499,999,999 | Direct RS01 subject to reserve and provisional 15 bps limit | No supported route |
| 1,500,000,000 or more | Delayed PW01 subject to stake, rent and coverage | Same |

PD01 refuses a positive gap (6145). PW01 refuses a smaller V3 gap (6074). The default program rejects RS01 as invalid instruction data. The retired JS01 cannot open a round. Settlement of old receipts, recovery, migration and principal placement supply no alternative preparation. Cargo has empty default features and no separate production profile.

At the historical December ratio with an illustrative 1/1000 fee, a gap of 1 admits no input, 2 yields no SOL, and 100 and 1,000 cost 3 and 2 lamports respectively. Both exceed the trial cap. At 16,839 the debit is 16,839 for 12,549 units. The fee consumes 13 units. Output is 16,821 and cost is 18 including one rounding lamport. A reserve with only 16,820 available fails until replenished. At the delayed boundary the Bank requires operational rent and an eligible source. The quote projects one leg before cooldown. Only liquid resources enter escrow at preparation.

**Open decision.** Accept waiting under the default rules or separately qualify a production direct route with an explicit cost and liquidity policy. Waiting can be indefinite without further contributions. A real increase in the gap to the delayed threshold still requires rent, stake capacity and eventual inactivity. Direct support would add pool and cost exposure and can still refuse tiny amounts. An ordinary permanent DS01 contribution of one lamport closed a one-lamport gap in both Banks and was integrated once. No automatic top-up or sponsor debit exists for this gap.

## Local checks

Use Node 24.19.0, Rust 1.97.1 and [Anza platform-tools v1.54](PIV1_ROUNDING_AND_INITIALIZATION.md#reproduction). The first test below is offline. The second explicitly reads Testnet. For the default build remove only the two feature switches in memory.

```bash
node --test validation/grant-review/route-cost.test.cjs
node --test validation/grant-review/check-current.cjs
export PIV1_PLATFORM_TOOLS="$HOME/.cache/solana/v1.54/platform-tools"
script=validation/direct-reserve/build-sbpfv3.sh
bash "$script" out/december
bash -c "$(sed 's/--no-default-features --features testnet-bounded-recovery,testnet-direct-reserve-prototype//' "$script")" "$script" out/default
runner=validation/grant-review/replay-bank.py
for suite in routes recovery payment genesis; do
  python3 "$runner" "$suite" --candidate out/december/reserve.so \
    --sha256 32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d
done
python3 "$runner" routes --candidate out/default/reserve.so \
  --sha256 2cd389fd4c911b31a107bfda801edd48e3fa3df8a0845c72b9e82ec539b7d225
python3 "$runner" recovery
```

- **Recovery.** [Both local incidents](../validation/genesis-bank-runtime/tests/grant_recovery.rs) start with a synthetic first collection and 77-lamport loss. After four genuine local Squads votes, the partial case executes the remaining pool and Stake leg. Collection fails in epochs 1–5, succeeds in epoch 6 and restores rent. Both cases settle and integrate once to Idle. December SP02 places the productive remainder with zero correction.
- **Payment.** [Fresh local genesis](../validation/genesis-bank-runtime/tests/fresh_genesis.rs) uses the offline HTFP `sol-vault` address vector. With zero active guardians the System transfer adds 12,341 spendable lamports above unchanged rent. The receiver neither signs nor executes. This tests only PIV1 payment. The route fixtures use one active guardian.
- **Blocked.** M4 remains **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. M5 is **NOT READY**. Public D-114 stays suspended. Atomic startup, zero-active KIF treatment, direct cost policy, deployment identities, operational rent, independent guardian custody and recovery powers remain open for production. Four key approvals cannot establish independent operators.
