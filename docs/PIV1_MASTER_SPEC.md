# PIV1 protocol specification

This guide describes the Config V2 vault and V3 distribution round deployed on Solana Testnet on 30 November 2026. It records the economic rules behind the program. The architecture guide maps them to the implementation. The public receipts identify the exact build and the economic effects of the installation. [Architecture](PIV1_TECHNICAL_ARCHITECTURE.md) · [Deployment and receipts](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md)

## Contributions and protected value

Contributed SOL and official JitoSOL become permanent vault capital. Contributions create no depositor balance, redemption right or personal claim on yield. The program records incoming contributions in pending custody, separate from the historical assets that can earn distributable yield. At integration it recognizes the full SOL contribution and the full value of pending JitoSOL at the authenticated pool ratio. Spending pending SOL to fund a distribution still requires full replacement coverage. Receipts arriving after the snapshot cannot enlarge that round’s outgoing entitlement. [Contribution handlers](../programs/piv1/src/contribution_execution.rs) · [Integration](../programs/piv1/src/pending_integration_execution.rs)

The protected high-water mark (HWM) is measured in lamports. The historical JitoSOL position is valued in whole lamports using the official pool’s total lamports and outstanding pool-token supply. At preparation the program uses checked integer arithmetic:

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

The program uses eligible pending SOL first, then available prior-cycle yield. The remaining outgoing shortfall selects the route. Zero uses liquid funding. The December Testnet profile uses the official Jito stake pool’s SOL reserve for a positive shortfall below 1,500,000,000 lamports. The [default build](PIV1_TESTNET_OBSERVER.md#funding-decision) lacks a V3 route in this interval. At or above that threshold it uses delayed stake withdrawal, subject to the current delegation minimum, source capacity, residual coverage and temporary rent. Protected native principal and operating rent are excluded from available liquidity. The ordinary protected pool deposit and delayed withdrawal instructions enforce an on-chain configured slippage ceiling of one basis point. [Routing and book value](../programs/piv1/src/integrations/liquidity.rs)

For the direct route, the exact book debit is the difference between the historical position’s floored value before and after the JitoSOL spend at one authenticated ratio. The program verifies the pool fee and bounds the combined fee and rounding cost on the actual native output. The installed profile requires `(book debit − native output) × 10,000 ≤ book debit × 15`. The **15-basis-point ceiling is approved only for this Testnet trial**. Insufficient spendable reserve leaves the round and clocks unchanged. New rounds cannot use the former Jupiter DEX route. Previously frozen DEX receipts retain their own settlement terms. [Direct reserve calculation](../programs/piv1/src/integrations/reserve_withdrawal.rs) · [Trial evidence](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md)

Only one round can be active. The ten-day interval starts at successful preparation and uses the Solana Clock. A valid technical insufficiency has a separate 24-hour retry rule. Malformed calls cannot extend that clock, and the retry rule does not defer a technically sufficient round. Settlement pays all beneficiaries atomically. Integration recognizes the pending contributions and returns the round to Idle. [Timing](../programs/piv1/src/state/timing.rs) · [State transitions](../programs/piv1/src/state/transitions.rs)

<a id="11-kif-guardian-system"></a>
## Guardian rewards and governance

<a id="112-activity"></a>
Only an authenticated, signed heartbeat marks a current guardian active in the Clock-derived 2,592,000-second period. A governance vote carries no KIF credit. With active guardians, net KIF plus prior collective carry is divided equally among the active members, with the remainder carried forward. With zero active guardians, the floored half adds to protected principal and the remainder carries. Earned claims survive guardian rotation. Only the earned guardian can sign and receive their claim, including under the isolated claim path during a global pause. [Reward allocation](../crates/piv1-math/src/lib.rs) · [Claims](../programs/piv1/src/kif_claim_execution.rs)

Six keys govern through Squads Vault 0, with four approvals and no mandatory timelock. Governance can upgrade the entire program and alter its rules. Normal settlement is permissionless and uses the frozen destinations. The Testnet signatures establish control of four distinct keys. Independent operation by six people remains unverified. [Squads authentication](../programs/piv1/src/squads_execution.rs) · [Independent review](PIV1_INDEPENDENT_REVIEW.md)

<a id="1313-existing-rent-protection-and-future-receiver-funding"></a>
## Rent and protected custody

Config V2 records separate technical funding for each permanent SOL vault. A lower rent floor releases no economic yield. If the runtime minimum rises above recorded coverage, an independent sponsor can fund the exact shortfall. The sponsor acquires no claim or authority. Temporary stake and metadata rents return to operational custody on closure. Beneficiary transfers pay native SOL to the frozen addresses, with no receiver CPI. [Rent top-up](../programs/piv1/src/rent_top_up.rs) · [Finalization](../programs/piv1/src/withdrawal_finalization_execution.rs)

The current qualification limits, including the M4 waiver and open Mainnet decisions, are in the review guide. The earlier full specification preserves detailed predicates and their historical development context. [Qualification and limits](PIV1_INDEPENDENT_REVIEW.md) · [Full historical specification at the pre-cleanup commit](https://github.com/HoldTheFuckingPosition/PIV1/blob/45a39263bcfb3f8bf353cc577bae77a26b4ad93e/docs/PIV1_MASTER_SPEC.md)
