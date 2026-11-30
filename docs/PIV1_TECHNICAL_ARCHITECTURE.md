# Architecture and trust model

The public source implements the Config V2 profile that initialized the isolated Solana Testnet vault on 22 November 2026. The funded Config V1 vault has a different program address and ELF. Each has its own custody and history. [Deployment records](QUALIFICATION.md)

## Follow one contribution

1. A contributor sends SOL or official JitoSOL. The vault issues no depositor shares or redemption rights. Explicit deposits stop during a pause. An unsolicited transfer remains available for reconciliation.
2. Pending custody isolates new capital from the productive position, an active distribution and existing guardian debt. Integration recognizes the contribution at its full authenticated book value. Direct staking uses the official stake pool. In Config V2 the first contribution uses externally acquired JitoSOL and atomic contribution and integration.
3. The program values the productive position in lamports at the authenticated pool ratio. Checked integer arithmetic and conservative rounding protect the principal and its high-water mark. A price drawdown can delay the next payout. It does not ordinarily reset the mark. Five permanent SOL accounts independently record their technical funding. A rent decrease creates no yield. A rent increase can hold financial operations until an external sponsor pays the exact shortfall.
4. A caller can prepare one eligible round. The program freezes its obligations and guardian snapshot. Gross rewards split 59% to the HTFP SOL vault, 19.5% to compounding, 19.5% to the Team Owner Pool and 2% to KIF. Costs, rounding and existing obligations affect the SOL available for settlement. Ordinary transfers to beneficiaries use their addresses without invoking recipient programs.

## Liquidity and settlement in the published profile

| Eligible outgoing SOL shortfall | Implemented route |
| --- | --- |
| Zero | Use liquid SOL. |
| Greater than zero and below 1.5 SOL | Bounded Jupiter/Manifest conversion. At one authenticated pool ratio the native swap output must cover at least 95% of the exact historical book debit, rounded up. Availability of the required external programs limits public Testnet execution. |
| At least 1.5 SOL | Direct delayed Jito withdrawal, subject to pool constraints, dynamic minimum and operating rent. Individual stake legs may cool down separately. |

An eligible caller initiates or finalizes legs using the pinned stake-pool and Stake interfaces. The active round, per-leg receipts and account checks bind quantities, rent and ordering. Settlement atomically pays native SOL and books compounding and KIF. Pending integration follows settlement. External callers provide transactions and fees. The program has no scheduler. [Full accounting, timing and recovery rules](PIV1_MASTER_SPEC.md)

## Governance and KIF

The upgrade authority is a Squads vault. Four of six member approvals can replace the whole executable, without a mandatory timelock. The published isolated V2 test used six keys under one operator. The threshold proves four signatures. Independent custody is a separate governance question. Administrative actions include pause, recipient changes, guardian rotation and bounded recovery. Ordinary settlement remains permissionless.

A signed heartbeat marks one guardian active in the current Clock-derived 2,592,000-second period. The round freezes membership and activity. Earned claims survive rotation. The earned guardian signs and receives an isolated KIF claim, including during pause. Debt, carry, rent and outside fees have separate accounting. A governance vote grants no heartbeat credit. [Guardian and pause requirements](PIV1_MASTER_SPEC.md#11-kif-guardian-system)

## Source map

| Review question | Entry point |
| --- | --- |
| Which instructions and account order does the program accept? | [Native instruction dispatch](../programs/piv1/src/instruction_boundary.rs) |
| How are book value, rounding and splits computed? | [Arithmetic](../crates/piv1-math/src/lib.rs) and [state transitions](../programs/piv1/src/state/) |
| How are pool, mint and external invocation results authenticated? | [Integration adapters](../programs/piv1/src/integrations/) |
| Where does settlement enforce custody? | [Settlement handler](../programs/piv1/src/settlement_execution.rs) |
| Which negative and boundary cases exist? | [Program tests and fixtures](../programs/piv1/tests/) and [runtime harnesses](../validation/) |
