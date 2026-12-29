# PIV1 technical architecture

PIV1 is a Solana program with program-derived accounts (PDAs) for configuration, custody, guardian rewards and one active distribution. Anyone can submit an ordinary lifecycle transaction. The program derives the route and amounts from authenticated account state and verifies the actual change in custody after each external program call. [Instruction dispatch](../programs/piv1/src/instruction_boundary.rs) · [Economic rules](PIV1_MASTER_SPEC.md)

## December 29, 2026 release

The [shared sBPFv3 image](PIV1_RELEASE.md) activates the small-gap route and bounded recovery without prototype features. The Loader binds the runtime program and ProgramData to the existing Squads Vault 0. Jito, Stake, Token and Squads program identities are fixed in the implementation. Program-derived accounts and launch recipients are bound at initialization. The [watch-only client](PIV1_TESTNET_OBSERVER.md) verifies the public Testnet instance independently.

## December 28, 2026 installation history

Slot 481619232 activated the 916,744-byte upgrade under the same Vault 0. [Release and receipts](PIV1_ROUNDING_AND_INITIALIZATION.md)

## November 30, 2026 installation history

The 30 November 2026 upgrade installed the 891,816-byte sBPFv3 program with SHA-256 `aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279` at finalized slot **470669821**. It upgraded the existing isolated Config V2 instance. The 22 November genesis used a different, 967,696-byte ELF. The earlier funded Config V1 instance has a separate program ID. An intermediate direct-reserve candidate targeted sBPFv0 and was qualified only in the local Bank. Testnet required the sBPFv3 rebuild. A clean build from the November 30 review tree reproduced the installed bytes. [Public upgrade and accounts](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md) · [Reproduction guide](PIV1_INDEPENDENT_REVIEW.md)

| Testnet identity | Address |
| --- | --- |
| PIV1 program | `FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR` |
| ProgramData | `Fr7sxef6YNEbN5k35tV3PCtG6r6CtNRY4MPNFsX2atVZ` |
| Squads V4 multisig | `2fAMcdsTDRbtoGfqhAM5zf4crQFaQFjWPJ5f23UqmeE5` |
| Vault 0 and ProgramData upgrade authority | `7h92e5jpcFZSTqtpyUJzKMfA5jVkG6scaMk7dUKXSsbJ` |

## State and custody

| Account group | Responsibility |
| --- | --- |
| Config and active distribution | Bind the pool, mint, authorities, beneficiaries, HWM and cadence. The round stores its sequence, frozen obligations, route receipts, accumulated leg results and completed summary. |
| Pending SOL and JitoSOL | Hold new contributions awaiting reconciliation and full recognition. |
| Principal JitoSOL and principal SOL queue | Hold invested capital and native principal awaiting staking. Direct staking uses the official pool and checked post-conversion value. |
| Operational SOL and distribution escrow | Supply recoverable temporary rent and isolate receipts for settlement, respectively. |
| Guardian registry, reward accounts and KIF SOL | Record membership and activity, individual earned balances, collective carry and the native SOL backing those obligations. |
| Temporary withdrawal leg and Stake account | Bind one withdrawal to its round, index, stake authorities, measured proceeds and rent advances. |

The handlers check account ownership, addresses and PDA derivations, signer and write privileges, pool/mint identities, source balances and aliases between protected roles. Pause blocks explicit deposits before their effects. Transfers already received in pending custody remain available for reconciliation. A failed instruction rolls back its economic changes. A failed public transaction can still charge its payer. [Account checks](../programs/piv1/src/accounts.rs) · [Custody state](../programs/piv1/src/state/custody.rs) · [Pending reconciliation](../programs/piv1/src/pending_reconciliation.rs)

## From Idle to settlement

The release can open rounds with liquid funding, direct Jito reserve withdrawal or delayed stake withdrawal. Jupiter was retired for new rounds. The settlement handler can still finish a DEX receipt frozen by an earlier version. [Route selection](../programs/piv1/src/integrations/liquidity.rs)

1. **Prepare.** Verify the Clock, cadence, current official pool and solvency. Freeze the sequence, obligations, recipients and guardian activity. Liquid funding or a successful direct reserve withdrawal yields `EscrowFunded`. The direct instruction invokes protected SPL `WithdrawSolWithSlippage` and checks the reserve debit, escrow credit, manager fee, burned tokens and remaining position. [Preparation](../programs/piv1/src/distribution_preparation_execution.rs) · [Direct reserve](../programs/piv1/src/integrations/reserve_withdrawal.rs)
2. **Complete delayed withdrawals.** A qualifying shortfall creates `WithdrawalActive` with a fixed JitoSOL target. Each initiation authenticates the validator and assigns a maximum safe amount subject to the current floors. A narrow exception can leave a minimum-sized remainder only when the first split exhausts the mandatory preferred source for an authenticated alternate that can fill that entire remainder. Finalization checks actual stake inactivity, collects to the fixed escrow and returns the two rent advances. The program distinguishes proceeds, cooldown rewards, losses and ambiguous credits. Ambiguous credits are reserved for principal. Every successful leg must reconcile before ordinary settlement. [Leg initiation](../programs/piv1/src/withdrawal_leg_execution.rs) · [Collection](../programs/piv1/src/withdrawal_finalization_execution.rs)
3. **Settle and integrate.** From `EscrowFunded`, one permissionless transaction pays the frozen HTFP and team addresses, funds KIF and records the round as `Settled`. A separate call integrates pending contributions in full, preserves earned claims and returns to `Idle`. Each step checks its expected phase to prevent duplicate payment. [Settlement](../programs/piv1/src/settlement_execution.rs) · [Integration](../programs/piv1/src/pending_integration_execution.rs)

A cooldown loss or a residual HWM failure can enter `RecoveryRequired`. The bounded recovery checks the incident, generation, balances and exact proposed destination under four-of-six governance. It can resume `EscrowFunded` when the target is complete or `WithdrawalActive` for a viable remainder. The resume instruction cannot move economic funds, erase the loss or waive a coverage deficit. Public D-114 execution remains suspended. [Recovery handler](../programs/piv1/src/recovery_execution.rs) · [Recovery test scope](PIV1_INDEPENDENT_REVIEW.md)

## November 30 qualification and limits

- **Public Testnet.** The direct reserve preparation, settlement and integration finalized. The reserve credited 4,108 lamports for a book debit of 4,113. The round returned to Idle. The 15-bps all-in ceiling applies to this Testnet trial. [Finalized evidence](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md)
- **Local Agave Bank.** The exact installed image completed a delayed round at the 1.5 SOL boundary. Both D-114 destinations ran under genuine Squads execution with local signers and a seeded 77-lamport loss. The partial branch initiated its remaining leg. Its subsequent collection and settlement were outside the case. A naturally eligible delayed round on public Testnet and public recovery remain unverified. [Delayed Bank record](evidence/grant-review/delayed-bank.json) · [Recovery Bank record](evidence/grant-review/recovery-bank.json)
- **Mainnet.** M4 is **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. The waiver leaves its exact qualification unverified. M5 overall readiness is **NOT READY**. Mainnet cost policy, custody arrangements and deployment approval remain open, as does independent security and economic review. [Qualification boundary](PIV1_INDEPENDENT_REVIEW.md)
