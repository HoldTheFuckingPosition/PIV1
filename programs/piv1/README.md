# PIV1 on Solana

The program holds permanent SOL and JitoSOL contributions, protects their recognized value and distributes eligible yield. The [protocol specification](../../docs/PIV1_MASTER_SPEC.md) sets out the accounting and governance. The [architecture](../../docs/PIV1_TECHNICAL_ARCHITECTURE.md) follows the accounts, instructions and external program calls.

| Start here | What to inspect |
| --- | --- |
| [Instruction boundary](src/instruction_boundary.rs) | Public instruction dispatch and validation |
| [State](src/state/) | Custody, distribution phases, timing and reconciliation |
| [Liquidity selection](src/integrations/liquidity.rs) | Liquid funding, direct Jito reserve withdrawal and delayed stake withdrawal |
| [Settlement](src/settlement_execution.rs) and [integration](src/pending_integration_execution.rs) | Beneficiary transfers, KIF and recognition of contributions |
| [Squads governance](src/squads_execution.rs) and [recovery](src/recovery_execution.rs) | Authority checks and bounded recovery |
| [Rust tests](tests/) and [shared arithmetic](../../crates/piv1-math/) | Instruction-level, state-machine and economic invariants |

The [independent review guide](../../docs/PIV1_INDEPENDENT_REVIEW.md#build-and-reproduce) gives the toolchain, feature flags and commands for reproducing the installed Testnet executable and running the tests. The [public receipts](../../docs/PIV1_DIRECT_RESERVE_TESTNET_RESULT.md) record the direct-reserve cycle.
