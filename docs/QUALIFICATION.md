# Deployments, evidence and open qualifications

## Which code ran?

| Scope | Program or source | Verified result |
| --- | --- | --- |
| Funded Config V1, Testnet | `GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux`, source `ae30dbf` | Finalized slot 466309305. ELF 956,856 bytes, SHA-256 `005b578cd53534828772c7c05d3f5d1354063ef3f2af0f7f98f88c7d6ee07465`. [Build and feature set](PIV1_2026_11_19_TESTNET_BUILD.md) · [Installation receipts](PIV1_2026_11_19_INSTALLATION_RESULT.public.json) |
| Isolated Config V2, Testnet | `FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR`, source `c791495` | Finalized slot 467766588. ELF 967,696 bytes, SHA-256 `2ea454e9eac013bab063651c6691bf1cf84fad3e5d3e0b67375f2603e4138109`. Fresh governed genesis and first JitoSOL contribution. [ProgramData, authority, four approvals and receipts](PIV1_2026_11_22_ISOLATED_TESTNET_V2.md) |
| Published production source in this tree | Config V2, strict initial valuation, recovery-enabled Testnet profile | The [source manifest](evidence/piv1-rent-v2/production-sources.sha256) and [build](BUILD.md) bind this tree to the isolated V2 ELF. The pre-installation [local qualification summary](evidence/piv1-rent-v2/qualification-summary.json) records the state at its own date. |
| D-113 candidates | `e876850`, default and combined features | Both locally built and undeployed. [Two distinct digests and tests](PIV1_2026_11_19_TESTNET_BUILD.md) |
| Direct Jito reserve withdrawal | Local candidate `a58d4d0` with a separate qualification record `70b6fb0` | Local ELF 919,416 bytes, SHA-256 `859efe8991a1c6e202dbde790aa44df44b7022fb12b280689fa0babe7710ae36`. It would replace the small-shortfall DEX path. Local Bank evidence only. The proposed total cost cap of 15 basis points awaits a decision. The public V2 build above still contains its published DEX path. |

## What remains open?

- **Public delayed withdrawal.** The earlier funded program demonstrated staking, a liquid-funded payout, integration and partial restaking. A naturally eligible delayed withdrawal, cooldown and downstream settlement still need public qualification. The isolated V2 genesis has its own narrower scope. [Funded lifecycle](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_FIRST_LIQUID_LIFECYCLE_20261106.md)
- **M4 OPEN_UNWAIVED.** The supported local deliverable was accepted with a reservation. The empirical internal-callee-failure case remains missing. Outer rollback, negative host tests and local Bank successes cover different cases. [Closure record](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_M4_CLOSURE_STATUS.md)
- **Recovery.** Genuine D-114 incident recovery remains open and platform-paused. Earlier synthetic recovery exercises have narrower artifacts and inputs. [Local recovery evidence](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_BOUNDED_RECOVERY_EVIDENCE.public.json)
- **Governance and migration.** Four signatures can upgrade the entire program without a mandatory timelock. One operator held all six keys in the isolated experiment. Config V2 has no Config V1 import instruction. External protocol availability and control of the upgrade authority remain material dependencies.
- **Mainnet admission.** The historical M5 public readiness gate remains open. The receipts above establish specific Testnet events. An independent professional audit, final acceptance and a Mainnet release decision remain separate. [Readiness register](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_M5_TESTNET_READINESS.md)

## Reproduction results

Comparison against the public tree at `70ef6ee`, using the recovery-enabled Config V2 build profile and locked dependencies. Counts below include red tests.

| Check | Before cleanup | Review tree |
| --- | --- | --- |
| Stripped V2 ELF | 967,696 bytes, deployed SHA-256 above | Fresh build in a separate target directory, byte-identical to the before build and retained deployed artifact |
| Local Agave Bank | Rent and genesis passed | Both passed. The seven rent records were identical. Genesis executed 33 packets with the same statuses, wire sizes, fees, loaded bytes and economic outcome. The local signers are generated for each run and measured compute varied within the declared limits. |
| Host Rust workspace, 45 targets | 643 passed, 10 failed across runnable targets. One additional property target failed to compile. | 655 passed, the same 10 failed. All 12 cases in the repaired property target passed. Zero ignored. |
| Release-matched V2 offline client | 8 passed | 8 passed |
| Retained CLI and V2 client suites combined | 95 passed, 31 failed on the same retained cases | 95 passed, same 31 failed |
| Historical wire transport and initializer suites | 21 passed, 4 failed | 21 passed, same 4 failed |
| Root TypeScript check, spike type check and offline client test | Passed | Passed |

The full pre-cleanup Node invocation reported 108 passes and 32 failures. The difference consists of 13 passing checks for the historical startup operator and one file-level refusal of the historical loader suite. That suite requires a distinct 894,552-byte ELF (`e29735e1467da98ecddb1eea9fd25abaffa4a450bd899ddc137f7d8c0da35b99`) and did not run its individual cases. Both suites remain available in the immutable operator sources below. Archiving them gives no additional pass.

The PIV1 model property generator exercises liquid and delayed rounds. Its test oracle previously lacked an exhaustive arm after the swap enum variant was added. The oracle now fails if this generator unexpectedly produces a swap. No seed, assertion or generated case was removed. The ten pre-existing host failures are listed below so a reviewer can rerun each target with `cargo test -p piv1 --locked --features testnet-bounded-recovery --test TARGET CASE`.

| Target | Failing case |
| --- | --- |
| `economic_normalization` | `destination_and_active_pending_ledger_overflows_precede_effects` |
| `genesis_initialization` | `native_boundary::native_initializer_preserves_full_state_rent_and_prefunds_for_both_topologies_and_runtime_ids` |
| `genesis_preflight` | `rent_parameters_and_aggregate_shortfall_overflow_reject_without_prefund_aggregation` |
| `genesis_recipients` | `fresh_recipient_identities_bind_approved_keys_indices_rent_and_zero_genesis_without_mutation` |
| `guardian_clock_authentication` | `runtime_program_rent_and_initialized_config_constraints_are_preserved` |
| `kif_claim_execution` | `malformed_envelopes_and_invalid_state_reject_before_encoding_or_persistence` |
| `pending_reconciliation` | `checked_offset_overflow_rejects_before_either_ledger_changes` |
| `state_persistence` | `invalid_typed_states_cannot_be_encoded_as_before_or_replacement` |
| `withdrawal_finalization_execution` | `original_rent_is_recovered_and_ambiguous_stake_excess_is_reserved_separately` |
| `withdrawal_leg_execution` | `exact_complete_state_oracle_covers_fee_roles_prefunds_rents_and_burn_lag` |

The historical clients carry source digests for earlier account layouts, dispatch and integration code. Their source checks and dependent CLI assertions still fail on this newer source. The historical transport suite also retains failing cases. A green V2 client run covers its eight release-specific checks.

The release evidence links 19 V2 Testnet transactions. A read-only check of their original signatures returned the recorded finalized slots and successful status for all 19.

## Historical evidence

The source tree at `70ef6ee166efdba937b256ebc4e86a01a5ddb9b7` retains the complete pre-cleanup public record. To review a historical campaign, open its report and use the source, artifact and feature profile named there. The campaign-specific pins, operator tests and raw receipts describe the original version. The earlier build helpers include host-specific paths and stale source checks.

| Question | Immutable record |
| --- | --- |
| What decisions and earlier qualifications led to this release? | [Decision register](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_DECISIONS.md) · [Pilot checkpoints](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_PILOT_STATE.md) |
| Where are individual task results, failures and explicitly unexecuted cases? | [Task reports](https://github.com/HoldTheFuckingPosition/PIV1/tree/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs) · [Detailed test plan](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_TEST_PLAN.md) |
| How were past launch and validation packages checked? | [Source-bound runners, pin manifests, operator and regression tests](https://github.com/HoldTheFuckingPosition/PIV1/tree/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/tools) · [Historical offline planners and fixtures](https://github.com/HoldTheFuckingPosition/PIV1/tree/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/clients/cli) |
| Which early proof used a separate probe program? | [Jito spike and public evidence](https://github.com/HoldTheFuckingPosition/PIV1/tree/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/research) |
| What was installed before the 19 November update? | [D-112 installation and governed migration](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_D112_INSTALLATION_RESULT.public.json) |
