# PIV1 Testnet observation and route checks

## Watch once

Install the pinned dependencies with `npm ci --prefix spikes/task-0.4-jito --ignore-scripts`. From the repository root, run one read-only observation.

```bash
node validation/grant-review/observe-current.cjs
```

The [observer](../validation/grant-review/observe-current.cjs) checks the Testnet genesis and one finalized bank including Clock. It authenticates [the current image](PIV1_RELEASE.md), the executed Squads transaction and proposal at index 5, Vault 0, membership, custody, KIF, recipients and pool. Rent and fee queries are separate estimates. The fee sample is an unsigned empty message. The observer loads no wallet and sends no transactions. It exits after one observation.

Read `limits` and `nextAction` even when `status` is `OBSERVED`. Use the reported slot and UTC time. Amounts are lamports or raw JitoSOL units. The reported economic SOL balances exclude technical reserves. Stop on a nonzero exit, stale or missing inputs, custody discrepancies or mismatched identities. Obtain a fresh observation after any change. Never learn deployment pins from the endpoint being checked.

## Funding decision

The [release build](PIV1_RELEASE.md#reproduce) computes outgoing obligations after flooring the gross shares. It uses eligible pending SOL and then prior-cycle yield. The remaining positive shortfall selects the withdrawal path. Run `node validation/grant-review/route-cost.cjs` offline to compare exact integer projections with the historical December and old default profiles.

| Shortfall in lamports | New round | Preconditions |
| --- | --- | --- |
| 0 | Liquid PD01 | Positive obligations, adequate liquid funding and replacement coverage |
| 1 through 1,499,999,999 | Direct RS01 | Positive input and output, both 100 bp ceilings, reserve and coverage |
| At least 1,500,000,000 | Delayed PW01 | Stake capacity, temporary rent, protected withdrawal and eventual inactivity |

PD01 rejects a positive gap (6145). PW01 rejects a smaller V3 gap (6074). A wrong route cannot select the retired DEX, a subsidy or a new clock. [Compiled entrypoints](../programs/piv1/src/distribution_preparation_execution.rs) · [Local Bank cases](../validation/genesis-bank-runtime/tests/readiness_routes.rs)

| Gate | Next action |
| --- | --- |
| Cadence 6038 | Recheck after the last successful preparation plus 864,000 seconds. |
| Technical insufficiency 6039 | Wait until the last valid insufficient attempt plus 86,400 seconds to record another insufficiency. A viable preparation need not wait for this retry clock. |
| Stale pool 6046 | Wait for maintenance and authenticate the current epoch again. |
| No positive input 6074, zero output or excessive cost 6077 | Wait for changed yield, fees or conversion. Inspect both exact fractions. |
| Inadequate reserve 6076 | Requote after liquidity returns. Rent is protected. |
| Operational funding 6020 or missing source | Check separate leg rent, delegation minimum and authentic source capacity. |

At the historical ratio used by the Agave suite, the 16,839-lamport debit delivers 16,821. With only 16,820 available the withdrawal fails, then succeeds after local replenishment. A delayed quote projects a single split before cooldown. Only actual collected funds can settle. A positive estimate never authorizes a submission.

A voluntary DS01 contribution bundled with PD01 is permanent if the bundle succeeds, even when a stale quote made that contribution unnecessary. If preparation fails, both instructions roll back together. The payer can still incur a network fee. Neither the observer nor the program initiates a top-up.

## Reproduction and history

See [builds, current clients and Bank tests](PIV1_RELEASE.md#reproduce). The [December 28 tree](https://github.com/HoldTheFuckingPosition/PIV1/tree/d2f809065f0e5d08770df3780dfd688000d17bc0) retains the 15 bp profile, the historical default build without a small-gap route, and the index 4 observation. The [November tree](https://github.com/HoldTheFuckingPosition/PIV1/tree/f9714d1a2b6bab1106b7b3b14b386d1bc83325b1) retains index 3. Historical observers and pre-upgrade capture tools should refuse the current deployment. Public D-114 remains suspended.
