# PIV1 protocol specification

This guide describes the Config V2 vault and V3 distribution round in the [29 December release](PIV1_RELEASE.md). The [architecture](PIV1_TECHNICAL_ARCHITECTURE.md) maps the economic rules to their implementation.

## Contributions and protected value

Contributed SOL and official JitoSOL become permanent vault capital. Contributions create no depositor balance, redemption right or personal claim on yield. The program records incoming contributions in pending custody, separate from the historical assets that can earn distributable yield. At integration it recognizes the full SOL contribution and the full value of pending JitoSOL at the authenticated pool ratio. Spending pending SOL to fund a distribution still requires full replacement coverage. Receipts arriving after the snapshot cannot enlarge that round’s outgoing entitlement. [Contribution handlers](../programs/piv1/src/contribution_execution.rs) · [Integration](../programs/piv1/src/pending_integration_execution.rs)

The protected high-water mark (HWM) is measured in lamports. The historical JitoSOL position is valued in whole lamports using the official pool’s total lamports and outstanding pool-token supply. Preparation uses checked integer arithmetic.

```text
gross yield = max(0, historical asset value + recorded prior-cycle yield − protected HWM)
```

Pending contributions, rent and separately owed guardian rewards are excluded from the historical yield basis. A decline does not reduce the HWM. Full contribution recognition, retained compound and applicable retained dust increase protected value. A recovery up to the HWM creates no new distributable yield. [Distribution arithmetic](../programs/piv1/src/state/distribution.rs) · [Checked math](../crates/piv1-math/src/lib.rs)

## Distribution of rewards

| Destination | Share of eligible gross yield | Treatment |
| --- | ---: | --- |
| HTFP reserve | 59% | Native SOL to the configured HTFP beneficiary |
| Permanent compound | 19.5% | Retained as protected principal |
| Team Owner Pool | 19.5% | Native SOL to the configured team beneficiary |
| KIF | 2% | Native SOL custody for guardian claims and collective carry |

Each gross allocation is floored independently. Preparation freezes the beneficiaries, guardian membership and activity for the round. After authorized costs, settlement divides the actual funded outgoing amount using relative weights of 5,900, 1,950 and 200, floors each result and caps it at the corresponding gross obligation. Dust remains in the vault. External transaction fees belong to the payer. In the November 30 public cycle, 5,111 lamports of gross yield produced 996 lamports of permanent compound, 3,010 to HTFP, 995 to the team and 102 in additional KIF liability. [Settlement](../programs/piv1/src/settlement_execution.rs) · [Observed accounting](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md)

## Liquidity and cadence

The program uses eligible pending SOL first, then available prior-cycle yield. A zero residual shortfall uses liquid funding. A shortfall from 1 through 1,499,999,999 lamports uses the official Jito SOL reserve when safe. At or above 1,500,000,000 it uses delayed stake withdrawal, subject to delegation minimum, source capacity, residual coverage and temporary rent. Protected native principal and operating rent are excluded. The separate protected pool deposit and delayed withdrawal paths retain the one-basis-point limit. [Routing and book value](../programs/piv1/src/integrations/liquidity.rs)

For a new direct round, use one authenticated ratio `T/S` of total lamports to outstanding pool units. For historical units `Q` and spend `n`, the debit is `D = floor(Q*T/S) − floor((Q−n)*T/S)`. Native output `O` must satisfy `0 < O ≤ D ≤ shortfall`. Both the nominal pool fee and total withdrawal cost including rounding are capped at **100 basis points inclusive**. No flat charge applies.

```text
fee_numerator × 10,000 ≤ fee_denominator × 100
(D − O) × 10,000 ≤ D × 100
```

The program compares checked wide integers, requires the deterministic quoted minimum and verifies the actual escrow, reserve, burn, manager fee and residual coverage. A tiny quote, stale pool, excessive cost or insufficient reserve cannot start the round or advance its clocks. No new round can use Jupiter. Frozen direct and DEX receipts settle on their own terms. [Direct withdrawal](../programs/piv1/src/integrations/reserve_withdrawal.rs) · [Gate and retry guide](PIV1_TESTNET_OBSERVER.md)

Only one round can be active. The ten-day interval starts at successful preparation and uses the Solana Clock. A valid technical insufficiency has a separate 24-hour retry rule. Malformed calls cannot extend that clock, and the retry rule does not defer a technically sufficient round. Settlement pays all beneficiaries atomically. Integration recognizes the pending contributions and returns the round to Idle. [Timing](../programs/piv1/src/state/timing.rs) · [State transitions](../programs/piv1/src/state/transitions.rs)

<a id="11-kif-guardian-system"></a>
## Guardian rewards and governance

<a id="112-activity"></a>
Only an authenticated, signed heartbeat marks a current guardian active in the Clock-derived 2,592,000-second period. A governance vote carries no KIF credit. With active guardians, net KIF plus prior collective carry is divided equally among the active members, with the remainder carried forward. With zero active guardians, the floored half adds to protected principal and the remainder carries. Earned claims survive guardian rotation. Only the earned guardian can sign and receive their claim, including under the isolated claim path during a global pause. [Reward allocation](../crates/piv1-math/src/lib.rs) · [Claims](../programs/piv1/src/kif_claim_execution.rs)

Six keys govern through Squads Vault 0, with four approvals and no mandatory timelock. Governance can upgrade the entire program and alter its rules. Normal settlement is permissionless and uses the frozen destinations. The Testnet signatures establish control of four distinct keys. Independent operation by six people remains unverified. [Squads authentication](../programs/piv1/src/squads_execution.rs) · [Independent review](PIV1_INDEPENDENT_REVIEW.md)

<a id="1313-existing-rent-protection-and-future-receiver-funding"></a>
## Rent and protected custody

Config V2 records separate technical funding for each permanent SOL vault. A lower rent floor releases no economic yield. If the runtime minimum rises above recorded coverage, an independent sponsor can fund the exact shortfall. The sponsor acquires no claim or authority. Temporary stake and metadata rents return to operational custody on closure. Beneficiary transfers pay native SOL to the frozen addresses, with no receiver CPI. [Rent top-up](../programs/piv1/src/rent_top_up.rs) · [Finalization](../programs/piv1/src/withdrawal_finalization_execution.rs)

The [release record](PIV1_RELEASE.md) lists the current qualification limits. The earlier full specification preserves detailed predicates and their historical development context. [Qualification and limits](PIV1_INDEPENDENT_REVIEW.md) · [Full historical specification at the pre-cleanup commit](https://github.com/HoldTheFuckingPosition/PIV1/blob/45a39263bcfb3f8bf353cc577bae77a26b4ad93e/docs/PIV1_MASTER_SPEC.md)
