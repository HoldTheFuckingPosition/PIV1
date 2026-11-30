# PIV1 Master Specification and Technical Handoff v0.2

## Local direct-reserve prototype for strict V2

For this local Testnet prototype, the founder selects direct reserve withdrawal for a positive distribution shortfall below 1,500,000,000 lamports. Zero stays liquid, equality and larger retain delayed withdrawal. Insufficient reserve leaves the round Idle with its cadence intact. For the isolated public Testnet trial, the founder approved a maximum all-in cost of 15 bps of the exact historical book debit, including Jito fees and rounding. Established D-107/D-108 deployment history and frozen receipts keep their original scope. [Prototype rule and evidence](PIV1_DIRECT_RESERVE_LOCAL.md)

## D107/D108 hybrid economics — installed on Testnet under D109

The founder now selects liquidity by the actual SOL shortfall after existing eligible contribution/carry funding: zero stays liquid; positive below1500000000lamports uses Jupiter; equality or larger retains delayed Jito withdrawal. P006's older DEX exclusion is historical only for this planned small-shortfall path. No extra economic SOL buffer is permitted. Percentages, protected principal/HWM, official Jito book valuation, full contribution integration, floors, cadence, atomic beneficiary settlement and existing delayed protections remain. DEX execution loss may reduce outgoing value only; D108 fixes the maximum combined realized loss at500bps of exact official Jito book debit and requires actual swap-only SOL >= ceil(debit * 9500 / 10000), excluding rent/prefunds/unrelated credits; caller/admin/API overrides are forbidden. See [D107](PIV1_DECISIONS.md#d-107--confirmed--hybrid-distribution-liquidity-direction-permissionless-price-admission-open) and the [bounded Phase A design](PIV1_HYBRID_LIQUIDITY_DESIGN.md). D109 has now installed the exact882256-byte hybrid ELF047c819b on the SAME Testnet Program through genuine Squads4-of-6 and finalized the existing Idle round migration toV2/924bytes. Config, completed summary, cadence, custody and HWM are unchanged. [Exact finalized evidence](PIV1_PILOT_STATE.md). Authentic Jupiter/Manifest execution remains local-only: latest public Testnet observation still lacks executable supported external programs. D109 is consumed and stopped; no public swap, Mainnet acceptance or new live scope is implied.

## PROVISIONAL Testnet experiment under D087: initial principal conversion rounding

This is an explicitly **PROVISIONAL / TESTNET ONLY** technical experiment under the standing founder mandate D087, not an accepted Mainnet economic-policy change. The accepted specification below remains the baseline. The captured existing Testnet10SOL position and official zero-fee pool ratio require a real one-lamport quantization cost for the initial full SOL-to-JitoSOL conversion. Exact no-loss partial lots and retained SOL dust cannot solve that captured ratio within the10SOL principal budget; external sponsor coverage needs additional funding/custody classification and atomic receipts. Ceiling asset valuation or reducing recorded principal/HWM is rejected.

An explicitly enabled, default-off `testnet-initial-principal-rounding` build may admit ONLY the authenticated native principal-deposit profile for existing disposable program `GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux`, ONLY the pristine full10000000000-lamport initial historical queue, and ONLY exact before-value10000000000/after-value9999999999. Require recordedHWM=historicalSOL=cumulativeContribution=10000000000, historicalJito/pending/yield/KIF/carry/noncontributioncumulatives allzero, initialdistributionsequence0, no preparation/insufficiency timestamps, Idle and no completed-round history. Success empties the historicalSOLqueue and leaves positiveJito units; later withdrawal history also prevents reuse. No serialized layout change or migration-reserve reuse. All existing earlier account/authority/custody/pool/zero-fee/output/slippage/checked-arithmetic/CPI/exact-receipt gates remain. Strict default builds and legacy/model profiles keep zero-loss/HWM-coverage admission.

The one lamport is a disclosed **internal conversion quantization cost / actual initial asset shortfall**, not rent, an external transaction fee, a contribution reduction, positive yield or a fabricated asset. Keep recorded principal/HWM10000000000, actual token units and conservative floor-valued assets9999999999; the existing before/after staking event records the loss. Recovery up to unchangedHWM yields zero; only actual value aboveHWM may become yield under existing rules. Candidate source, targeted tests, real Bank CPI/rollback proof, full-ELF build and exact existing Squads4-of-6 upgrade package must be independently reviewed before any new effects.

A feature and program identity do not cryptographically identify a Solana cluster. The operational package MUST verify Testnet genesis `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY` and bind the exact candidate feature/source/artifact/identities/bounds/originals; this artifact is excluded from Mainnet use and final economic-policy acceptance. Old consumed scopes/UNKNOWN/HOLD remain unchanged. The original sequence1 prototype was rejected against decoded actualsequence0; its test records remain historical, not qualification evidence for the corrected branch.


**Current Git publication authority — D-066 (2026-10-27):** the founder authorizes normal main fast-forward of the 46 reviewed integration commits after `d20560807450117b95b1f9135bba181e00325775` through `4653970016d5e2cfcfd568517175dca872c9eb82`, plus this separately reviewed documentation checkpoint. This publishes the recorded D-061 implementation and M5 preparation/evidence at their exact scopes. It changes no approved requirements and grants no deployment, signing, funds, authority, artifact selection, Mainnet or M4 waiver. A/B/C remain consumed; complete original-lifetime qualification stays OPEN. **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.** Final refs/review: `/home/jerem/piv1-pilot-checkpoints/main-publication-20261027-a/publication.json` after execution; [D-066](PIV1_DECISIONS.md#d-066--confirmed--founder-authorized-main-publication-through-the-public-pin-cost-checkpoint).

**Historical Git publication authority — D-057 (2026-10-24):** the founder authorizes normal main fast-forward of the 34 reviewed integration commits after `b7e30b2` through `14df40a`, plus this separately reviewed documentation checkpoint (35 commits total). This is publication only: M4 OPEN_UNWAIVED, M5 NOT READY, rejected PyPy, consumed D-056 and the unresolved original-hash ≥40-height dispatch condition remain unchanged. Exact final refs and publication checks belong to `/tmp/piv1-main-publication-20261024-ag/publication.json`; prior dated branch/evidence statements retain their historical scopes. [D-057](PIV1_DECISIONS.md#d-057--confirmed--founder-authorized-main-publication-of-34-reviewed-continuations) grants no live operation or future blanket main authority.

**Current founder decision — D-049 (2026-10-21):** exact Testnet candidate and disclosed bootstrap exception selected; supported local M4 deliverable accepted only with its empirical reservation. M4 stays TECHNICALLY INCOMPLETE / OPEN_UNWAIVED. M5 preparation/independent review continues; no signing/deployment/additional funds/authority/Mainnet action is authorized. Separate explicit authorization of the completed exact future package is required. No economics or technical criterion below changes. See [current preflight](PIV1_TESTNET_STARTUP_PREFLIGHT.json).

**Historical sequencing authorization — D-039 (2026-10-18 UTC):** M5 PREPARATION is explicitly
authorized while M4 remains TECHNICALLY INCOMPLETE with one unwaived evidence
criterion. This narrowly changes D-034 sequencing, not the economic or technical
requirements below. The rejected operation/drafts stay stopped; the delivery-scope
proposal remains pending. The [single M5 readiness register](PIV1_M5_TESTNET_READINESS.md)
records actual read-only Testnet observations and outstanding deployed-compatibility,
transaction/governance, identity and funding/workflow proof. Public package NOT READY;
deployment NOT AUTHORIZED. Next prepare bounded compatibility and offline native-ABI
assembly with separate review. Earlier M5-unauthorized clauses below describe their
historical scope; no new main-publication or sensitive-operation authority follows.

**Historical D-035 — Founder-authorized main integration (2026-10-12), completed at `2f8d083`:** authorized publication of
the eight reviewed commits from `1054ff3` through `c481433` plus the technically
validated Task 2.51 fixture/settlement correction and necessary checkpoint records.
Normal fast-forward only; Git and the pilot publication receipt identify the
result. Historical integration-only restrictions for this exact sequence are
superseded. Full M4, founder acceptance, M5 and live-operation gates remain open.

**Historical D-033 — Founder-authorized main integration (2026-10-03), completed at `1054ff3`:** the founder
requests publication of all validated work to main. This covers the seven reviewed
Tasks 2.40–2.46 commits through `7624f93bf55721cb74687677a26c51fcf25cd669`,
plus this reviewed authorization/checkpoint record, by normal fast-forward from
`8912cfeffcd83fa12cc1a68937a9de8dd5c6b091`. Status: **TECHNICALLY VALIDATED /
FOUNDER-AUTHORIZED MAIN INTEGRATION** within the recorded task scopes. Git and the
[pilot checkpoint](PIV1_PILOT_STATE.md) record the resulting publication identity.
This supersedes the historical integration-only restrictions for this exact
sequence, without broader founder acceptance or live-operation permission.
M2/full M3–M6 remain open; next implement protected withdrawal initiation and
Stake deactivation. Existing tests/artifacts are verified retained evidence;
this documentation/publication operation reruns no tests/builds.

**Historical D-031 — Founder-authorized main integration (2026-09-28):** the founder
explicitly requests publication of all already-validated work missing from main.
This covers Tasks 2.33–2.39 and D-030 guidance through
`bf32d87e06a2d54c8e1c0192faaa7855d246dbc0`, plus the reviewed authorization record,
by normal fast-forward from `4cc4ea11e87c2f1a2f85b9ed48358f2a881821b3`.
Git and the [pilot checkpoint](PIV1_PILOT_STATE.md) record the resulting publication.
Status: **TECHNICALLY VALIDATED / FOUNDER-AUTHORIZED MAIN INTEGRATION**.
This is integration authority, not broader founder acceptance or live-operation
permission. At publication M2 had not started; see the current checkpoint for later
integration-only work.

**Current execution priority (D-030, 2026-09-28):** the first complete
founder-testable lifecycle on Solana Testnet through real production paths.
Follow the ordered milestones and blocker rule in the
[execution plan](PIV1_CODEX_EXECUTION_PLAN.md) and
[active checkpoint](PIV1_PILOT_STATE.md). This changes scheduling, not the accepted
economics or requirements below. Historical task-level next-step/stop statements
are evidence history; they do not override D-030. Main, founder acceptance and
sensitive live-operation gates remain unchanged.

Current M4 closure checkpoint (2026-10-18): [finite closure review](PIV1_M4_CLOSURE_STATUS.md)
reconciles the supported lifecycle and governance requirements. AB executes the
existing full delayed lifecycle on the current production artifact; no economics,
code or dependency change is introduced. The stopped/unwaived internal-callee-
failure criterion prevents full M4 completion. D-039 separately authorizes M5
preparation with that reservation. Historical
profiles and live-readiness limits retain their documented scope.

Retained runtime checkpoint (2026-10-18): [Task 2.53](TASK_2_53_GUARDIAN_SET_SYNCHRONIZATION.md)
validates supported one-seat synchronization through actual local production paths
across three liquid cycles. Existing earned debt, frozen old-round entitlement,
retired claims and future-revision activity remain exact; external rent funding
and current 4/6 authority do not change economics or imply live Squads validation.
M4 remains incomplete, the blocked internal-failure case stopped/unwaived and M5
unauthorized. Prior profiles retain their original source/artifact scope.

Retained implementation checkpoint (2026-10-18): [Task 2.53](TASK_2_53_GUARDIAN_SET_SYNCHRONIZATION.md)
implements supported one-seat guardian synchronization after external Squads
membership change and fresh current 4/6 approval. New revision records preserve
old earned ownership and identity-bound activity; external rent funding does not
change economics or layouts. Host/static SBF pass; actual production runtime is
pending. The current authority observation proves no historical multisig continuity
or old-set replacement votes. Full M4 remains open; M5 is unauthorized.

Retained recipient checkpoint (2026-10-18): [Task 2.52](TASK_2_52_RECIPIENT_UPDATES.md)
implements required M2 recipient updates under exact current 4/6 approval and the
supported same-multisig System-vault profile. Host tests and strict SBF pass;
actual runtime Z now validates update/old-round settlement/new-round preparation
and settlement with exact complete-map, event, CPI and rollback/retry evidence.
Prepared destinations and accepted economics remain unchanged. Guardian replacement
is implemented within Task 2.53, with runtime still pending. The [M4 closure analysis](PIV1_M4_CLOSURE_STATUS.md)
remains the historical dependency rationale. M4 is incomplete; the blocked internal-
failure gate remains stopped/unwaived, and M5 remains unauthorized.

Retained economic-normalization validation: Y closes the bounded supported economic-normalization runtime
gap through real donor transfers, the production thirteen-account handler and
onward settlement/integration. It recognizes 60 lamports / 11 units once, preserves
current payouts and ends with book value equal to HWM 121,955,000,075. Root and
separate review check complete maps, actual CPI/events, repeat no-op and selected
late-outer rollback/replay/retry. See the [review follow-up](PIV1_M4_NORMALIZATION_CLOSURE_REVIEW.md).
Production/five ELFs and accepted economics remain unchanged. This is one active
profile with zero KIF debt at normalization, not exhaustive coverage or M4 completion.
M5 remains unauthorized.

Historical closure review (2026-10-18, before Y): the bounded [economic-surplus analysis](PIV1_M4_NORMALIZATION_CLOSURE_REVIEW.md)
finds the supported §7.8 normalization path implemented, with no demonstrated code
defect. Retained O/S/U/V/W/X2 contain no invocation of this distinct handler;
pending-only reconciliation does not move economic-vault excess. Next close one
supported active mixed-surplus production lifecycle through normalization and later
integration, preserving obligations and HWM. No tests/builds/runtime were rerun in
this source/evidence review; unsupported categories and accepted economics are unchanged.

Retained validation: X2 closes the bounded P-023 positive-withdrawal-fee runtime
gap through actual two-leg withdrawals, finalization, net settlement and pending
integration. Fee ceilings total 7,891,251 units; fixed compound stays 2,109,545,454
lamports, with final protected HWM 121,955,000,003. Root and separate review audit
complete maps and actual TransferChecked/burn/event evidence. Validation-tool
corrections and retained attempts are explicit in the [pilot checkpoint](PIV1_PILOT_STATE.md).
Production and five ELFs remain unchanged. General fee regimes remain unproved;
M4 remains incomplete. M5 is not authorized. No accepted economics change.

Historical closure review (2026-10-18, before X2): the bounded [P-023 analysis](PIV1_M4_P023_CLOSURE_REVIEW.md)
finds nonzero withdrawal-fee support in the inspected production path, without a
demonstrated defect. The corresponding positive-fee runtime evidence remains open;
next validate one supported multi-leg profile with exact net payouts and protected
compound/HWM. This does not expand the principal-deposit fee policy or waive any
other M4 requirement. No tests/builds/runtime were rerun in this source review.

Historical validation: runtime W closes the bounded A-004 later principal compounding
runtime gap. After three completed production cycles, the protected pool instruction
converts 2,458,999,998 lamports into 1,891,538,460 token units at the current 13:10
ratio. HWM 27,159,000,000, full prior completion summary, KIF liability/carry, pending
and rents remain exact; two economic lamports remain. Refusals 6032/6028, late-outer
rollback, replay and distinct retry pass complete maps and actual event/CPI checks.
Root passed 42 runner tests, one locked/offline Bank build and W; separate review
binds the exact retained S prefix and independently derives the added suffix.
Production and five ELFs are unchanged. This bounded zero-fee/book-value-preserving
conversion does not complete all M4 requirements or authorize M5 under D-034.

Historical closure review (2026-10-18, before W): [A-004 boundary six](PIV1_M4_A004_CLOSURE_REVIEW.md)
has a production path and host support, but no actual post-completion principal
compounding transaction in retained O/S/U/V evidence. Initial pre-cycle deposits
do not close the later boundary required by sections 9.10/10.1. The next bounded
M4 work is this protected deposit after completed pending integration, with exact
category/HWM/summary preservation and rollback/retry evidence. No production defect
or economic change is established. This is source/document review only; runtime V
remains the latest validated execution, and full M4 closure remains outstanding.

Historical V validation: Task 2.51 runtime V completes positive withdrawn-stake cooldown
reward accounting through the later production cycle. A balanced synthetic 10,000-
lamport reward observation before real cooldown updates withdrawn stake and delegation,
without changing original rents, authorities, credits or PIV state. Real Stake execution
permits finalization at epoch 14; first settlement excludes the reward, pending
integration preserves it as next-cycle yield, and a later liquid cycle splits
5,900 / 1,950 compound / 1,950 team / 200 KIF. Final HWM is 121,955,001,953.
This is not native inflation or live-yield proof. Root passed 36 runner tests, one
locked/offline Bank build and actual V; separate review audits all 120 account maps
and nine actual events. Production and five ELFs are unchanged; prior host/SBF and
O/N/P/Q/S/U results are retained, not rerun. The [current evidence register](PIV1_TEST_PLAN.md)
keeps the stopped internal-failure case and independent requirement closure open.
M4 is incomplete; M5 remains unauthorized under D-034. No economics change.

Historical U validation: Task 2.51 runtime U proves the normal P-029–P-031 valid-
insufficiency branch: Config-only attempt timestamp, exact 24-hour retry, unchanged
existing ten-day preparation clock, malformed-input preservation and sufficient-
attempt bypass through the production instruction path. Root passed 30 runner tests,
a corrected locked/offline Bank build and actual U; the first two-literal compile
failure is preserved. Separate review checks all 56 complete account snapshots.
U uses unchanged production/ELFs and explicit synthetic time/reserve inputs, ends
at sufficient WithdrawalActive preparation, and claims no second completed cycle.
At that checkpoint, positive withdrawn-stake cooldown reward-to-later-split, the
stopped internal-failure case and final independent closure remained open. M4 is incomplete; M5 remains unauthorized under D-034. No accepted
economic requirement below changes.

Historical S validation: [Task 2.51](TASK_2_51_REAL_PRODUCTION_LIFECYCLE.md)
is **IN PROGRESS / REPEATED-CYCLE CADENCE AND KIF CARRY VALIDATED**. S executes
actual initialization/bootstrap and three liquid preparation/settlement/integration
cycles. Declared synthetic Clock timestamps prove exact ten-day preparation cadence,
successive zero-active KIF periods, later active allocation and frozen eligibility.
Complete maps prove full pending/HWM integration, carry, rent and selected rollback/
replay/retry. Final HWM 27,159,000,000, earned KIF 66,499,998, collective carry two.
Root passed 24 runner tests, two corrected Bank builds and actual runtime S. The
first JSON macro compile failure and R’s final cache-observation failure remain
preserved. A read-only current-slot cache check corrects that fixture mismatch.
Production, caller and five ELFs are unchanged. Prior O/P/Q and host/SBF evidence remain retained,
not rerun. S does not newly execute Stake or prove natural walltime progression.
M4 still needs an internally mutating callee failure and independent requirement
closure plus any demonstrated blocker. Governed recovery exit, synthetic governance,
unsigned transport/signatures and adapter limits remain. Main stays `2f8d083`;
publication is D-026 integration-only. D-034 requires STOP before M5 once M4 is
complete, pending explicit founder authorization. M5 has not started; no live action.

The earlier October 15 documentation-only evidence reconciliation
reconciles retained results without new execution. It identifies actual valid-
insufficiency/24-hour retry and positive withdrawn-stake cooldown reward-to-later-split
coverage as then open, alongside the stopped internal-failure case and final closure.
U subsequently establishes bounded valid-insufficiency evidence; V establishes the
bounded positive reward-to-later-split path under its explicit synthetic inputs.
Host/model coverage of those branches is not actual local runtime proof. O's external
reserve appreciation is a different input. No economic rule or milestone gate changes.

Historical implementation evidence: [Task 2.50](TASK_2_50_POST_SETTLEMENT_PENDING_INTEGRATION.md)
is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE**: production pending integration now
moves remaining custody, adds full contribution value to protected HWM and commits
an Idle completion summary atomically. Root passed 10 focused tests, 591 host tests +1 doctest/eight gates and strict SBF,
with separate review. Actual new-path VM/Bank and complete local lifecycle remain
open. Publication is integration-only; main remains 1054ff3.

Previous implementation: [Task 2.49](TASK_2_49_ATOMIC_DISTRIBUTION_SETTLEMENT.md)
is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE**: production settlement now couples
exact frozen-recipient payments, KIF/carry and protected-HWM accounting. Root passed
10 focused tests, 581 host tests +1 doctest/eight gates and strict SBF, with separate review.
Recovery pays nobody; actual new-path VM/Bank proof and pending integration remain
open. Publication is integration-only; main remains 1054ff3.

Previous implementation: [Task 2.48](TASK_2_48_WITHDRAWAL_FINALIZATION.md)
is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE**: production finalization now
recovers original rent and atomically closes metadata with cumulative accounting.
Ten focused tests, 571 host tests +1 doctest/eight gates and strict SBF passed after
a reviewed test-only overflow correction. Ambiguous Stake excess fails closed;
actual new-path runtime proof, settlement/pending integration and full lifecycle
remain open. Publication is integration-only; main remains at 1054ff3.

Previous implementation: [Task 2.47](TASK_2_47_PROTECTED_WITHDRAWAL_INITIATION.md)
is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE**: protected active-source
withdrawal and immediate Stake deactivation now use current proofs, deterministic
prefund-safe PDAs and atomic CPI/state handling. Corrected source passed 10 focused
tests, 561 host tests +1 doctest/eight gates and strict SBF with separate review.
The first SBF frame rejection and narrow correction are retained in the report.
New-path VM/Bank, finalization/settlement/integration and full lifecycle remain open.
Main remains at the D-033 publication 1054ff3; new publication is integration-only.

Previous implementation: [Task 2.46](TASK_2_46_WITHDRAWAL_PREPARATION.md) is
**TECHNICALLY VALIDATED / FOUNDER-AUTHORIZED MAIN INTEGRATION** under D-033.
Production withdrawal preparation now binds an active source, runtime Stake minimum,
current rent and conservative multileg/HWM proofs. Root passed 10 focused tests, 551 host tests +1 doctest/eight gates and strict SBF
with separate review. Valid insufficiency updates only its clock/event. Actual
protected leg execution, new-path VM/Bank and full lifecycle remain open. D-033 authorizes publication of this validated scope to main; economics and live
gates remain unchanged.

Previous implementation: [Task 2.45](TASK_2_45_LIQUID_DISTRIBUTION_PREPARATION.md) is
**TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE** on integration.
Production no-yield/liquid-funded preparation now uses current pool valuation and
guardian/Clock snapshots. Ten focused tests, 538 host tests +1 doctest/eight gates
and strict SBF passed with separate review. Withdrawal shortfall rejects before
any effects/cooldown until real protocol minimum/source proofs exist. New-path
VM/Bank and full lifecycle remain unproved; main stays `8912cfe`.

Previous implementation checkpoint: [Task 2.44](TASK_2_44_PROTECTED_PRINCIPAL_DEPOSIT_RUNTIME.md)
is technically validated and pending founder acceptance on integration. Accepted
Task 2.6 principal conversion now uses a protected pinned SPL deposit, preserving
zero-fee, historical-value/HWM, native-funding quarantine and supply-lag rules.
Ten focused tests, 528 host tests +1 doctest/eight gates and strict SBF passed.
The full adapter and new-path VM/Bank proof remain open. Next is production
distribution preparation and its required authenticated protocol facts. Economics,
serialized layout and main/acceptance/live gates remain unchanged.

Previous implementation checkpoint: [Task 2.43](TASK_2_43_INITIAL_BOOTSTRAP_RUNTIME.md)
is technically validated and pending founder acceptance on integration. Initial
bootstrap uses current authenticated pool valuation and exact same-asset transfers,
with stored-supply burn-lag handling and initial-only native-funding quarantine.
Ten focused tests, 518 host tests +1 doctest/eight gates and strict SBF passed.
No economic rule, serialized layout or legacy pure API validation changed. New-path
VM/Bank execution remains unproved. Next is protected principal SOL staking with
the required pinned deposit adapter component; accepted fee/HWM rules and all
main/acceptance/live gates remain. M2 and the remaining lifecycle stay incomplete.

Previous implementation checkpoint: [Task 2.42](TASK_2_42_ECONOMIC_NORMALIZATION_RUNTIME.md)
is technically validated and pending founder acceptance on integration. Accepted
economic-surplus normalization is exposed through the production boundary, with
same-asset transfers, per-vault obligation coverage and per-CPI integrity checks.
Ten focused tests, 508 host tests +1 doctest/eight gates and strict SBF passed.
No economic rule, ledger layout or pending/HWM definition changed. Token-native
recovery/bootstrap compatibility and new-path VM/Bank execution remain unproved;
M2 continues with principal bootstrap/current valuation. Main/acceptance/live limits
remain unchanged.

Previous implementation checkpoint: [Task 2.41](TASK_2_41_CONTRIBUTION_RUNTIME_INTAKE.md)
is technically validated and pending founder acceptance on integration. Explicit
SOL/JitoSOL transfers into authenticated pending custody enforce D-032 pause and
exact postconditions. Nine focused tests, 498 host tests +1 doctest/eight gates
and strict SBF compilation passed; actual new-path VM/Bank execution is unproved.
Accepted accounting/state layouts remain unchanged. M2 is still in progress;
bootstrap/integration and later lifecycle/adapter/Testnet work remain open.

Previous implementation checkpoint: [Task 2.40](TASK_2_40_GUARDIAN_RUNTIME_OPERATIONS.md)
is technically validated and pending founder acceptance on integration. Production
heartbeat and Squads-authorized pause/unpause have focused/full host and strict
SBF compilation evidence; their actual runtime execution remains unproved. M1
remains complete within Task 2.39's original initializer scope; M2 is in progress.
D-032 separately resolves explicit deposit rejection during pause. State layouts,
confirmed economic accounting, main/acceptance and live-operation limits remain.

Current coordination workflow: founder decision **D-026** activates
[PIV1_TECHNICAL_PILOT_MANDATE.md](PIV1_TECHNICAL_PILOT_MANDATE.md).
[PIV1_PILOT_STATE.md](PIV1_PILOT_STATE.md) records current work and inspected
evidence. Economic/security requirements below are unchanged; technical
progression under the mandate must never be presented as founder acceptance.

**Project:** HTFP Project  
**Component:** PIV1 - Perpetual Income Vault 1  
**Document date:** 2026-09-08
**Document language:** English for implementation clarity  
**Founder discussion language:** French  
**Status:** Phase 0, the complete Phase 1 foundation and Tasks 2.1–2.2 are founder-accepted. Phase 2 remains in progress; Tasks 2.3–2.19 are founder-accepted within their recorded scopes at `d9f3371be6ecb586675e3b38edcc57bd6e9519f8` (D-027, 2026-09-14). The accepted milestone is published to main; separately reviewed documentation commits maintain its acceptance records. Tasks 2.20–2.23 genesis preflight, allocation, same-call initialization and unsigned transport validation are TECHNICALLY VALIDATED / FOUNDER-AUTHORIZED MAIN INTEGRATION under D-028, for implementation `3282e1ebabcb0cd88491d48a391565b8b100afa7` plus reviewed records. This is integration authority, not broader founder acceptance. Task 2.22 completes Token/state initialization as an undispatched library function; native readiness and runtime proof remain deferred. Task 2.24 adds a distinct same-call genesis Token-native prefund normalization path on integration, TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE; original external rent obligations and zero initial ledgers are preserved. Task 2.25 adds read-only fresh recipient-vault identity preflight with the same pending-acceptance status on integration; full recipient control remains unproved. Task 2.26 connects those checks to a fixed normalized initialization profile before effects and after every successful CPI; it remains pending founder acceptance on integration. Root executed 468 host tests +1 doctest/eight gates on that source. Task 2.27 adds unsigned host transport evidence for the complete 35/34-account fixture, pending founder acceptance on integration. Root and writer each passed 15 Node tests plus eight old/sixteen new report cases; the old CLI output is byte-identical. The 468 Rust tests +1 doctest/eight gates are retained after all 92 input hashes matched, not rerun in Task 2.27. Historical Task 2.14 SBF evidence covers its earlier artifact only. See [current checkpoint](PIV1_PILOT_STATE.md) and [integration review](PIV1_INTEGRATION_REVIEW_2_3_TO_2_19.md).

Task 2.28 is TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE on integration:
a compatible private preflight memory correction resolves target stack diagnostics while preserving native/account ABI
and economics. Its final source passed 469 host tests +1 doctest/eight gates and
a strict current-source SBF build after two rejected attempts. Its current artifact
passed 24 local SBF tests/70 cases, with 1629 complete account records independently
checked. These are claim/pending paths with synthetic fixtures; undispatched
genesis receives no runtime or total heap-sufficiency claim. See the
[Task 2.28 report](TASK_2_28_CURRENT_SBF_RUNTIME_REFRESH.md).

Task 2.29 is TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE within its
build-only scope: isolated synthetic caller/callee probes prepare the existing
read-only 32/31-account recipient preflight. Writer and root each passed 10 Rust
boundary tests +9 runner tests; strict SBF compilation and separate static review
passed for both artifacts. No probe runtime, actual Squads governance, initializer
or full recipient-control proof follows. Production source/ABI/economics remain
unchanged; earlier host/runtime/transport evidence is retained, not rerun. See the
[Task 2.29 report](TASK_2_29_GENESIS_PREFLIGHT_PROBES.md).

Task 2.30 is TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE for keyless local
execution of those exact probes. Twelve runtime tests/cases and eleven runner
regressions passed; root independently checked 1674 complete account records.
Both 32/31-account profiles execute height-two SBF CPI with actual Instructions,
Clock and Rent, exact privilege/data checks and read-only preservation. The first
host build failed on a test-support module path; a minimal test-root re-export
resolved it before the clean second build and successful first runtime. Separate
source, build/binary and evidence review passed. Success consumes 288277/282070 CU
under the explicit 1.4m ceiling/default 32-KiB heap, exceeding 200k. This proves only
these preflight fixtures: no actual Squads governance, complete initialization,
mutating rollback or full recipient control. Production sources, ABI, economics,
probe bytes and historical inputs remain unchanged. Earlier suites are retained,
not rerun. See [Task 2.30](TASK_2_30_GENESIS_PREFLIGHT_RUNTIME.md) and the checkpoint.
Its publication is complete at `6238088`.

Task 2.31 is TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE for three
validation-only initialization artifacts. The fixed 35/34-account synthetic caller
invokes the unchanged full recipient-checked normalized initializer; a canonical-ID
Token wrapper permits only InitializeAccount3 through pinned SPL Token 8. All
ordinary-host entrypoints fail closed. Root passed 15 boundary tests, 11 runner
regressions, zero-example doctest discovery and warning-denied docs. The first
strict SBF build passed without diagnostics; separate artifact review passed.
No new SBF execution, initialization/resource/rollback or actual Squads/control
proof follows. Production sources, ABI, dependencies, economics and historical
artifacts remain unchanged. Earlier suites are verified retained evidence, not
rerun. See [Task 2.31](TASK_2_31_GENESIS_INITIALIZATION_PROBES.md). That build-only
task was published at `60193d6`; its evidence scope remains historical.

Task 2.32 is TECHNICALLY VALIDATED / FOUNDER-AUTHORIZED MAIN INTEGRATION under
D-029. Thirteen local runtime cases and thirteen runner tests passed against
the three exact unchanged Task 2.31 artifacts. Root and separate review each
checked 2040 complete account records, exact state/Token bytes, original rent
debits, native prefund normalization and zero initial ledgers. Both 35/34-account
profiles succeed with fresh and mixed-prefund fixtures. Four successes consume
1063693/1057103/984673/978083 CU with default 32-KiB heap/explicit 1.4m ceiling;
no ordinary 200k-budget claim follows. First build and runtime failures arose
from two test-harness assumptions; minimal reviewed corrections preserved all
independent oracles and both failed attempts. Final build/run and separate review
passed. Eight early rejects and one late second-instruction failure are checked;
raw initialized state followed by Mollusk output discard does not prove Bank
rollback or failed-CPI atomicity inside initialization. Actual Squads/ALT, complete
recipient control, funding provenance, native initializer exposure and Testnet
readiness remain open. Production sources/ABI/economics and historical artifacts
are unchanged; 326 earlier logs are verified retained evidence, not reruns.
Only the new profile adopts independently verified installed libexpat bytes;
no installation or old-pin edit occurred. See [Task 2.32](TASK_2_32_GENESIS_INITIALIZATION_RUNTIME.md).
D-029 authorizes normal main/integration publication of the reviewed Tasks
2.24–2.32 after final checks; Git records the exact commit. This supersedes the
historical integration-only publication limits above without granting broader
founder acceptance or live authority. Save/STOP; Task 2.33 is NOT STARTED.


Task 2.33 is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE** for
initializer-internal resource failures and retries. Root passed **13 runner tests
and eight runtime tests/sixteen message cases**; root and separate review each
checked **2400 complete account records**. Both 35/34 profiles cover fixed
200k pre-effect exhaustion and actual first/second Token-CPI exhaustion, including
paused mixed prefunding. Exact partial raw state, original rent debit, 144-lamport
normalization, zero unwritten state buffers and protected accounts are checked.
Each actual returned-original vector then initializes successfully in a fresh
runtime at the existing 1.4m-CU ceiling/default 32-KiB heap. This is Mollusk output
discard/retry evidence, not Bank rollback or recovery from committed partial state.

A first runner execution failed two temporary-path fixtures; a first runtime
failed the two exact preflight-error expectations. Minimal reviewed test-only
corrections preserve strict guards, fixed budgets and all state/custody/trace
oracles. Final build/run and separate review passed; both failures remain recorded.
Production/probes/old harnesses/economics and dependencies are unchanged; all 119
tools/nine aliases match. No installation or old-pin refresh occurred. Earlier
448 logs are verified retained evidence, not reruns. See
[Task 2.33](TASK_2_33_GENESIS_INITIALIZATION_FAILURE_RUNTIME.md) for commands/hashes.
D-026 covers reviewed integration-only publication; main remains at `4cc4ea1`.
Broader founder acceptance, actual governance/control, funding provenance, native
initializer exposure and Testnet readiness remain open. **Save/STOP; Task 2.34 is
NOT STARTED.**

Task 2.34 is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE** for read-only
Bank prerequisite tooling: root passed 19 focused Python regressions and separate
review passed. The actual check reports NOT_READY (about 3.1 GiB available and
six direct candidate package paths missing); the explicit 8-GiB reserve is not a
measured build requirement. No dependency, production or economic behavior changed.
This establishes no Bank commit/rollback, native initializer or Testnet readiness.
See [Task 2.34](TASK_2_34_BANK_RUNTIME_PREREQUISITES.md) and the active checkpoint.
Reviewed publication is integration-only under D-026. Save/STOP; Task 2.35 is NOT
STARTED.

Task 2.35 is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE** for reversible
compiler-intermediate archiving only. Twenty-two focused regressions and an actual
archive/restore demonstration passed, with separate review. About 8.23 GiB is
available; all recorded executables, logs and source/cache are preserved. Production
and economics are unchanged. Retain the [documented recovery archive](TASK_2_35_BUILD_CAPACITY_RECOVERY.md).
No Bank execution or Testnet readiness follows. Task 2.36 is NOT STARTED.

Task 2.36 is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE** for isolated
Bank dependency authentication: 589 pinned registry packages/source trees and
successful locked/offline metadata, with separate review. Its source-reviewed
unsigned commit/account-reread recipe isolates fees and replay; no compile,
runtime, signature or Bank rollback proof follows. Production/economics and older
locks are unchanged. See [Task 2.36](TASK_2_36_BANK_DEPENDENCY_PREPARATION.md).
Native/resource prerequisites precede a bounded real Bank harness/build.
Integration-only publication under D-026; Task 2.37 is NOT STARTED.


Task 2.37 is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE** for native
System execution through actual local Bank commit/account rereads. Root passed
12 runner tests and four message cases; separate review independently checked all
100 account records. Late instruction failure preserves non-fee accounts with
exact fee retention; replay rejects and distinct retry succeeds on the same Bank.
Reviewed compatibility corrections led to a strict build with zero diagnostics;
all failed attempts remain recorded. Production and economics are unchanged.
This does not prove PIV1/SBF initialization, cryptographic verification, restart
durability or chain readiness. See [Task 2.37](TASK_2_37_BANK_COMMIT_ROLLBACK_SMOKE.md).
Integration-only publication under D-026; Task 2.38 is NOT STARTED.


Task 2.38 is **TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE** for the
unchanged full initializer probes through genuine local Bank commit/account
rereads. Root passed fifteen runner regressions and twelve message cases across
four profiles; 786 complete account records match its independent audit. Source,
command, binary and independent evidence reviews passed. Late failure
rolls back all non-fee state, exact fees remain, identical replay is fee-free and
a distinct retry succeeds with original rent/prefund accounting. First strict
build and runtime passed. Production/economics remain unchanged. This is synthetic
unsigned local validation, not real Squads/Token/Jito, valid packet/ALT transport,
failed in-initializer CPI, durability or live readiness. See
[Task 2.38](TASK_2_38_BANK_GENESIS_INITIALIZATION.md). Integration-only publication
under D-026; save/STOP before Task 2.39.


---

## 1. Document purpose

This document consolidates the current product, economic, accounting, governance, security, testing, and delivery decisions for PIV1. It is the starting source of truth for the dedicated PIV1 development chat and Codex work on the VPS.

It does not authorize:

- mainnet deployment;
- movement of real funds;
- creation or publication of secrets;
- transfer of upgrade authority;
- use of unverified recipient addresses;
- irreversible actions.

External protocol details, addresses, versions, fees, and constraints must be reverified against official sources before they are used in code or deployment scripts.

---

## 2. Mission

PIV1 is the first production infrastructure brick of the HTFP Project.

Its mission is to:

1. accept irreversible SOL and JitoSOL contributions;
2. hold productive principal for the very long term;
3. stake liquid SOL through the Jito stake pool;
4. measure yield conservatively in SOL lamports;
5. periodically allocate that yield according to fixed economic shares;
6. pay external beneficiaries in SOL;
7. compound a fixed share into principal;
8. compensate active KIF guardians;
9. remain maintainable through a 4-of-6 upgrade authority.

PIV1 is not a depositor yield product. Contributors receive no shares, claims, withdrawal rights, ownership rights, or individualized rewards.

---

## 3. Economic split

For every valid distribution cycle, gross yield is allocated as follows:

- **59%** - HTFP SOL reserve destination;
- **19.5%** - permanently compounded into PIV1 principal;
- **19.5%** - Team Owner Pool destination;
- **2%** - active KIF guardians.

Total: 100%.

All calculations use integer arithmetic. Outgoing amounts are floored. No rounding operation may cause PIV1 to distribute more than the amount conservatively available.

### 3.1 Outgoing versus retained yield

- Outgoing gross allocation: 80.5% of gross yield.
- Retained compound allocation: 19.5% of gross yield.

Jito withdrawal/protocol costs reduce the outgoing allocation. In a
multi-validator round, withdrawal fees and conversion floors are calculated
separately for every leg and then accumulated. They must not reduce protected
principal or the 19.5% compound allocation.

Solana transaction fees and priority fees are paid by the external fee payer that submits the transaction. PIV1 does not reimburse them.

---

## 4. Initial staking strategy

### 4.1 Initial asset

PIV1 V1 uses JitoSOL.

### 4.2 Entry path

PIV1 converts eligible SOL to JitoSOL by depositing directly into the Jito stake pool. No DEX is used for the normal entry path.

Phase 0 confirmed the direct protocol path. Production and later integration
tests must preserve these properties:

- direct SOL deposit receives JitoSOL in the same transaction;
- no DEX market slippage, while current pool-state drift is bounded by the
  confirmed protected-instruction policy;
- stake-pool deposit fees and token amount are derived from official pool state;
- the JitoSOL mint and stake-pool accounts are cluster-specific and must be validated;
- the PIV-owned JitoSOL token account remains controlled by a PIV PDA.

### 4.3 Exit path

After applying eligible SOL, a zero outgoing shortfall uses liquid funding.
A positive shortfall below 1,500,000,000 lamports selects the bounded D-107
Jupiter route. At equality and above, PIV1 selects delayed direct withdrawal
from the Jito stake pool, subject to the dynamic minimum, source, rent and
other ordinary admissibility checks.

The delayed lifecycle is:

1. fix the required total JitoSOL target through the official stake-pool path;
2. assign that target exactly across one or more validator withdrawal legs;
3. receive each leg in a deterministic stake account controlled by PIV1 authorities;
4. deactivate each successful stake leg immediately;
5. wait until each leg becomes withdrawable;
6. withdraw every leg's SOL into the same distribution escrow;
7. finalize the beneficiary distribution atomically only after all legs and cumulative accounting reconcile.

This path removes market slippage and liquidity impact but requires multiple transactions and an epoch/cooldown delay.

### 4.4 Future migration

The 4-of-6 upgrade authority may later migrate PIV1 to:

- another LST;
- another stake-pool implementation;
- native staking;
- another technically justified strategy.

The current program is intentionally upgradeable to survive protocol changes, bugs, deprecation, or catastrophic LST failure.

### 4.5 Production slippage policy

Production uses only `DepositSolWithSlippage` and
`WithdrawStakeWithSlippage`. Initial tolerance is 1 basis point. Config may set
0 or 1 bps, but the program has an immutable 1-bps hard cap and derives or
verifies every output floor itself. A caller cannot weaken a stored round floor.
Increasing the cap requires a reviewed program upgrade, not an ordinary
configuration transaction.

```text
require 0 <= configured_tolerance_bps <= 1
minimum_pool_tokens_out =
  floor(expected_deposit_units * (10_000 - configured_tolerance_bps) / 10_000)
minimum_lamports_out_i = max(
  runtime_minimum_delegation_i,
  floor(expected_withdraw_lamports_i *
        (10_000 - configured_tolerance_bps) / 10_000)
)
```

Preparation also stores the fixed round-level native floor. Its snapshot basis
must conservatively reserve for the maximum useful leg count and for both kinds
of split-call rounding: the extra ceiling-rounded pool-token fee and the extra
native-output floor that each separate SPL call may introduce. The maximum
useful leg count is derived from the fixed round target and a stored snapshot
technical leg-input floor; every leg must meet the greater of that stored floor
and its current technical minimum. Therefore even a configured tolerance of
zero never models a multi-leg round as one aggregate withdrawal. Per-leg current
quotes and the final cumulative delegated output must remain compatible with
the immutable conservative round floor.

Every operation also requires current pool/list validation, exact post-CPI
balance deltas, current dynamic minimums, and the residual-HWM invariant. Basic
unprotected variants are rejected for production.

### 4.6 Permissionless validator policy

The official PIV keeper queries Jito's current Preferred Withdraw Validator
List API and uses the minimum necessary number of recommended validators,
favoring large safe capacity while respecting the pinned SPL preferred-withdraw
and source-order rules. This HTTP recommendation is operational policy, not an
on-chain-provable invariant.

Any wallet may execute or resume a leg. There is no whitelist, caller reward,
fee reimbursement, or caller custody. A caller-supplied candidate must pass
strict pool, validator-list record/index, vote, derivation, status, epoch,
source-order, remaining-balance, minimum-delegation, mint, authority, liquidity,
slippage, and HWM checks. A different technically safe candidate is permitted
when the API is unavailable or a recommendation changes. This may cause limited
cooldown-reward or pool-rebalancing inefficiency, but cannot redirect or steal
principal, JitoSOL, stake, recovered rent, escrow, or final SOL. Guardians set
general policy, monitor, and pause verified incidents; they do not approve
routine candidates or legs.

---

## 5. Dedicated Program ID

PIV1 has a dedicated Solana Program ID.

Future PIVs may reuse libraries, patterns, tests, or modules, but must not automatically share PIV1 state or Program ID. Isolation prevents an authority/configuration mistake in another PIV from automatically affecting PIV1.

---

## 6. Assets accepted

PIV1 accepts:

- SOL;
- JitoSOL.

Deposits are permissionless and irreversible.

### 6.1 Explicit deposits

Under D-032, both `deposit_sol` and `deposit_jitosol` reject during emergency
pause before transfer or contribution-state changes. Direct transfers already
received remain reconcilable during pause; this does not permit staking or
pending integration while paused.

Recommended instructions:

- `deposit_sol(amount)`;
- `deposit_jitosol(amount)`.

These instructions may emit contributor, asset, amount, and timestamp/slot information.

### 6.2 Direct transfers

Solana accounts and SPL token accounts can receive transfers outside PIV1 instructions. PIV1 must tolerate and reconcile unexpected/direct balance increases as contributions.

Important limitation: PIV1 cannot automatically emit a custom deposit event for a transfer that did not execute a PIV1 instruction. The public dashboard may still detect such contributions by transaction indexing, but this is an off-chain concern.

### 6.3 No per-depositor state

PIV1 does not create one state account per contributor. Deposit-origin tracking is informational only.

---

## 7. Accounting model

### 7.1 Units

All protected-principal and high-water-mark values are denominated in SOL lamports.

JitoSOL token quantities remain integer token units with 9 decimals. Conversions use official stake-pool accounting and checked integer math.

### 7.2 Core accounting categories

PIV1 must keep these categories logically and, where useful, physically separated:

1. **Protected principal** - SOL-equivalent high-water-mark value.
2. **Principal JitoSOL assets** - JitoSOL controlled by the principal vault.
3. **Pending SOL contributions** - newly received SOL not yet reconciled.
4. **Pending JitoSOL contributions** - newly received JitoSOL not yet reconciled.
5. **Current-cycle gross yield** - calculated only at snapshot.
6. **Distribution obligation** - outgoing allocation reserved for the active cycle.
7. **Compound allocation** - retained 19.5% added to protected principal.
8. **Withdrawal legs and stake accounts** - bounded temporary metadata plus one Stake Program-owned cooldown account per successful validator leg.
9. **Distribution SOL escrow** - SOL ready for final payment.
10. **KIF claim liabilities** - amounts owed to active guardians.
11. **Technical rent balances** - operational lamports excluded from economic principal/yield where necessary.

### 7.3 High-water mark

The protected-principal high-water mark never decreases automatically.

If the SOL-equivalent value of historical principal falls below the high-water mark:

- distributable yield is zero;
- no recovery increase below the high-water mark is treated as yield;
- distributions resume only after value exceeds the high-water mark;
- guardians may upgrade/migrate the strategy if the loss is due to a protocol failure.

### 7.4 Conservative rounding

The phrase "round in favor of long-term safety" means:

- outgoing amounts are floored;
- distributable JitoSOL amount is floored;
- conversions never assume more SOL will be received than the official conservative calculation permits;
- fractions/dust remain inside PIV1;
- checked arithmetic is mandatory;
- no floating-point arithmetic is permitted on-chain.

### 7.5 Pending JitoSOL contributions

A JitoSOL contribution received after the last completed snapshot is not allowed to inflate historical yield.

At the next reconciliation, its current official SOL value is added to protected principal. Any JitoSOL appreciation occurring before reconciliation is conservatively treated as part of the contribution/principal, not distributable historical yield.

### 7.6 Pending SOL contributions

Pending SOL is used first to fund outgoing distributions.

This does not reduce the economic value of the contribution. When pending SOL pays an outgoing obligation, an equivalent amount of historical JitoSOL yield remains staked and is reclassified into principal.

Therefore, after a successful cycle:

`new protected principal = old protected principal + total new contribution value + 19.5% compound + retained conservative dust`

This holds whether the new SOL contribution was physically sent to recipients or staked into JitoSOL.

### 7.7 Contributions during active distribution

Contributions received after a distribution snapshot must remain pending and must not change that distribution's fixed obligations.

Their economic integration into historical principal/HWM waits until the active
distribution is finalized or recovered. Under later founder-accepted D-024,
already-received SOL/JitoSOL may be recognized in the pending ledgers during an
active distribution, pause or RecoveryRequired while preserving the complete
active round and all non-pending accounting. This does not authorize a new
transfer-handler policy or recovery transition.

### 7.8 Task 2.3 custody composition clarification

The bounded Task 2.3 implementation is founder-accepted within the D-027 milestone.
Its pure/host composition preserves P-014--P-016 using the existing serialized fields:

```text
physical economic pending SOL = recognized SOL awaiting integration
                             - committed active-round pending SOL use
physical principal JitoSOL = historical snapshot token units
                          - cumulative assigned fee-plus-burn input
```

At Idle both active offsets are zero; a completed summary supplies no fresh
offset. Pending JitoSOL has no withdrawal offset. A valid committed active round
requires schema, sequence, snapshot and accounting consistency plus atomic
custody movements coupled to its establishing transition. A pure numeric state
alone does not authenticate those movements.

The entire recognized SOL contribution remains eligible for the contribution
component of HWM at integration, even if physically spent for the fixed round.
Integration transfers only the remaining pending SOL and all pending token units.
Proven excess at an economic vault moves to dedicated pending custody and is
recognized once after its legitimate obligations and rent floors are covered.
The operational reserve is a separate category; its full balance is not a
contribution, and this implementation cannot derive unexplained operational
excess without an authenticated funding baseline. The supported host custody
locations and deferred handler/protocol evidence are specified in
[TASK_2_3_VAULT_RECONCILIATION_MODEL.md](TASK_2_3_VAULT_RECONCILIATION_MODEL.md).

---

## 8. Yield calculation

### 8.1 Source of truth

Yield uses the official Jito/SPL stake-pool exchange accounting, derived from verified pool state.

DEX prices are not used for principal or yield calculations.

### 8.2 Conceptual calculation

At a snapshot:

1. determine the current conservative SOL value of the historical principal JitoSOL position;
2. compare it with the protected-principal high-water mark, excluding pending contributions and technical rent balances;
3. if current value is not above the high-water mark, gross yield is zero;
4. otherwise, gross yield is the positive difference, subject to integer floors and protocol-account validation.

The exact formula must use the official SPL stake-pool functions or an independently reproduced and thoroughly tested equivalent. Codex must not invent exchange-rate formulas from memory.

### 8.3 Split calculation

Recommended denominator: 10,000 basis points or an exact rational structure that represents 59%, 19.5%, 19.5%, and 2% without floating point.

Example with basis points:

- HTFP: 5,900 bps;
- compound: 1,950 bps;
- Team Owner: 1,950 bps;
- KIF: 200 bps.

Each allocation is floored independently, and the remainder stays in PIV1.

---

## 9. Distribution cadence and state machine

### 9.1 Timing

A distribution preparation may begin no earlier than 10 days after the previous successful `prepare_distribution` snapshot.

The next 10-day interval begins when preparation is successfully recorded, not when final payment occurs.

However, only one distribution may be active. If the prior distribution has not been finalized, a new distribution cannot begin even if 10 days have elapsed.

The program uses Solana's Clock sysvar. No user-supplied timestamp is trusted.

### 9.2 Confirmed state predicates

- `Idle`
- `PreparedWithdrawal` with a nonzero remaining target
- `AssigningWithdrawalLegs`
- `WithdrawalTargetAssigned`
- `AwaitingLegInactivity`
- `PartiallyFinalized`
- `EscrowFunded`
- `Settled`
- `RecoveryRequired`

These names describe bounded header predicates and may coexist where, for
example, a ready leg finalizes while a target still remains. `Paused` is an
orthogonal configuration flag. Readiness is derived independently
for each stake leg from current Stake Program state, Clock, and Stake History;
it is not a caller assertion. The exact enum may be refined, but ambiguous state
combinations are forbidden.

### 9.3 `prepare_distribution`

Permissionless instruction.

Preconditions:

- program not paused;
- no active distribution;
- 10-day minimum elapsed;
- all required protocol and vault accounts validated;
- positive distributable yield;
- if Jito delayed withdrawal is required, the missing amount meets all technical stake-account/protocol minimums.

Actions:

1. reconcile the last completed state without incorporating contributions received after this snapshot begins;
2. calculate historical-principal value and gross yield;
3. calculate gross allocations;
4. fix the cycle's accounting values;
5. determine pending SOL available for outgoing payments;
6. determine JitoSOL withdrawal amount required for the shortfall;
7. credit the 19.5% compound to protected principal accounting;
8. record KIF period allocation data;
9. if liquid SOL fully covers outgoing payments, move to a finalizable liquid state;
10. otherwise store the fixed total JitoSOL withdrawal target and transition to `PreparedWithdrawal`; no validator leg is required in the preparation transaction;
11. store `prepared_at` from Clock.

No second cycle may be prepared until this cycle finishes.

### 9.4 Multi-validator delayed-withdrawal initiation

Each distribution keeps one reusable bounded `ActiveDistribution` header and
creates one temporary `WithdrawalLeg` metadata PDA plus one Stake Program-owned
`WithdrawalStake` PDA for every successful source:

```text
WithdrawalLeg:   ["withdrawal-leg", round_sequence_le_u64, leg_index]
WithdrawalStake: ["withdrawal-stake", round_sequence_le_u64, leg_index]
```

The header stores no unbounded vector. It stores the fixed total JitoSOL target,
cumulative assigned input, per-round cumulative withdrawal fees, burned units,
expected/delegated native output, finalized SOL, recovered rent, cooldown
rewards/losses, the next index, successful/finalized counts, target-assigned and
all-finalized flags, fixed beneficiary gross obligations, stored slippage floor,
and HWM proof values. Arithmetic uses checked `u128` intermediates and checked
conversion to bounded stored types.

For each permissionless initiation:

1. validate current official pool state and the supplied candidate;
2. enforce the on-chain preferred withdraw validator and pinned SPL source order;
3. calculate that source's maximum safe capacity after every required residual;
4. derive the maximum-safe fill, or the exact D-113 preferred-source partition below;
5. reject a caller-selected smaller or technically invalid amount;
6. derive unused `(sequence, leg_index)` metadata and stake PDAs;
7. advance current rent for both accounts from `OperationalSolVault`;
8. execute `WithdrawStakeWithSlippage`, set `PivAuthority` as staker and withdrawer, and deactivate in the same transaction;
9. record the exact input, per-leg fee, burn, delegated output, rent, validator, epoch, and slippage values;
10. atomically update the cumulative header.

A failed candidate attempt leaves the leg accounts and every cumulative counter
unchanged. `cumulative_jitosol_assigned` may never exceed the fixed target, and
no new leg may open after exact equality. Unique indices, the technical minimum,
maximum-safe fill, finite target, validated capacity, and available operational
rent bound useful leg creation without imposing a low economic distribution cap.
A candidate whose maximum-safe fill would strand a nonzero remainder below
the effective minimum is refused unless D-113 applies. The effective minimum
is the greater of the stored snapshot floor and the current technical floor.
In the exception the selected source must be preferred, and the caller supplies
one distinct, read-only, nonsigner Active Stake account whose source is
currently excluded by SPL preference. The program derives the first input as
`remaining_fixed_target - effective_minimum`. This input must meet the effective
minimum and be strictly smaller than maximum fill. It must leave the preferred
record at or below the selected alternate's SPL threshold using the exact
post-fee burn, floor redemption and projected ratio.

The alternate must be able to fill the entire remainder under the projected
post-leg state and satisfy the dynamic and stored minimums. The instruction
requires two available rent advances and rechecks the continuation against
observed post-CPI state before committing. The normal follow-up instruction
uses fresh authentication and maximum fill. The two legs are separate
transactions. The caller provides no amount, and the fixed target, round
minimum, slippage, HWM and useful-leg bound remain in force.

### 9.5 Cooldown monitoring and resumability

A keeper/CLI checks each recorded withdrawal stake account. The program validates
readiness from on-chain stake state and never trusts the keeper's assertion.
Different legs may become inactive in different epochs.

Another permissionless caller can resume safely:

- after only some legs were initiated, by quoting the remaining exact target;
- after a candidate becomes unavailable or an epoch changes, by refreshing pool,
  list, source, fee, and slippage data and selecting another valid candidate;
- after only some legs become inactive, by finalizing only ready legs;
- after only some legs finalize, from checked cumulative counts and totals;
- while the Jito API is unavailable, by supplying any candidate that passes all
  enforceable on-chain rules, accepting only the documented efficiency trade-off;
- after stale pool state, once permissionless SPL maintenance makes it current;
- after insufficient operational rent, once the approved operational category is
  replenished, without consuming a new leg index in the failed attempt.

### 9.6 Leg finalization and atomic distribution settlement

`finalize_withdrawal_leg` is permissionless. It validates the exact round, leg,
stake PDA, stake authorities, and inactivity; withdraws the complete stake
balance to the fixed `DistributionEscrow`; reconciles delegated SOL, cooldown
reward/loss, and recovered stake rent; updates cumulative totals atomically;
prevents replay; and closes or safely transitions temporary metadata while
returning its rent to `OperationalSolVault`.

`settle_distribution` is permissionless and is allowed only when:

```text
cumulative_jitosol_assigned == fixed_round_jitosol_target
successful_leg_count == finalized_leg_count
all successful stake accounts are finalized
fixed escrow and cumulative accounting reconcile
```

Settlement then atomically determines net outgoing SOL, transfers HTFP and Team
amounts, funds/credits KIF liabilities, and commits the fixed cycle accounting
and HWM delta. No beneficiary receives a partial multi-leg distribution. Pending
contribution integration and later principal SOL/Jito compounding remain separate
logical boundaries. If any required action fails, no beneficiary is paid twice
and the distribution remains resumable.

### 9.7 Technical minimum

No arbitrary economic minimum is required merely because the caller might lose money on transaction fees.

However, delayed withdrawal to a stake account may impose a mandatory technical minimum caused by:

- rent-exempt stake-account balance;
- current cluster minimum stake delegation;
- Jito/SPL pool withdrawal constraints;
- protocol fees;
- integer conversion floors.

Phase 0 confirmed the dynamic formula and demonstrated point-in-time boundaries;
Phase 1 must implement it and later tests must remeasure current values. Per-leg
feasibility also includes bounded metadata rent, candidate maximum safe
capacity, and a nonzero remaining target that is not stranded below the next
technical minimum. If pending SOL does not cover the outgoing obligation and
the required Jito withdrawal is below the technical minimum,
`prepare_distribution` must not lock PIV1 in an unfinishable cycle. Yield simply
continues accumulating.

### 9.8 Insufficient-attempt anti-spam cooldown

If a valid permissionless distribution attempt determines that the available outgoing amount is below the measured technical minimum:

- no distribution snapshot is created;
- no yield or contribution amount is reclassified;
- no withdrawal is initiated;
- the accumulated yield remains available for a later attempt;
- the program records the unsuccessful valid attempt time;
- another insufficiency evaluation is rejected for 24 hours.

A transaction that fails account validation, signature checks, arithmetic checks, or other preconditions must not update this cooldown. This prevents an attacker from extending the cooldown with malformed transactions.

The 24-hour retry cooldown is independent of the normal 10-day distribution interval. It does not reset the 10-day clock and cannot postpone a distribution once the amount is technically sufficient.

### 9.9 Single active distribution

PIV1 V1 permits only one successfully prepared distribution at a time. That one
round may have multiple concurrent validator withdrawal stake legs. Overlapping
distribution snapshots remain excluded; temporary legs are bound to the active
sequence and checked cumulative header.

### 9.10 Confirmed logical transaction boundaries

The production lifecycle preserves six logical boundaries:

1. distribution preparation and snapshot;
2. protected JitoSOL withdrawal plus immediate deactivation;
3. inactive-stake finalization into the fixed distribution escrow;
4. atomic beneficiary settlement and accounting;
5. pending-contribution integration;
6. later principal SOL/Jito compounding deposit.

Multi-validator rounds may repeat transactions inside boundaries 2 and 3, so
this is not a promise of exactly six transactions. Final stake withdrawal,
beneficiary fan-out, pending integration, and Jito compounding are not recombined
without later production evidence.

### 9.11 Cooldown rewards, losses, and rent

Each leg records its actual delegated output and original rent advances. From
the authenticated inactive Stake balance after original Stake rent, finalization
separates the portion above the current delegation as ambiguous excess. It
compares the rest with the recorded delegated output for ordinary cooldown
reward or loss. The full receipt moves to the fixed escrow and both original
rent advances return to operational SOL. A cooldown reward remains next-cycle
yield for the normal `59% / 19.5% / 19.5% / 2%` split in a later eligible cycle.

The confirmed 19 November 2026 policy reserves every ambiguous lamport in the
escrow for protected principal. Both collection paths record the exact receipt,
and the cumulative receipt, rent, payout-eligible receipt, reward and loss
totals reconstruct the reserve. A dedicated per-leg event describes its source
as ambiguous. The amount is excluded from the frozen round's payout funding,
existing principal coverage proof and next-cycle reward. Completion transfers
the escrow remainder to historical principal SOL and increases the HWM by the
reserved amount, separately from pending contributions. Later yield on that
protected capital follows normal policy.

A cooldown loss or residual-HWM failure enters `RecoveryRequired`. The
provisional V3 Testnet policy deducts authenticated losses once from conditional
outgoing NET and retains its governed resumption and solvency checks. Genuine
rent, custody or other liability deficits retain their existing guards. Current
account fields can establish the supported receipt categories without
recovering an indistinguishable historical loss or credit.

### 9.12 Per-leg cumulative accounting

The fixed round input is assigned with checked arithmetic. The ordinary
maximum-fill calculation is shown below. The deterministic D-113 exception
defined in §9.4 substitutes its verified first-leg input:

```text
remaining_i = fixed_round_jitosol_target - cumulative_jitosol_assigned
leg_input_i = min(remaining_i, candidate_maximum_safe_input_i)
require leg_input_i >= max(snapshot_leg_input_floor, current_technical_minimum_i)
fee_i = 0 if current_fee_denominator_i = 0, otherwise
        ceil(leg_input_i * current_fee_numerator_i / current_fee_denominator_i)
burn_i = leg_input_i - fee_i
expected_native_i = floor(burn_i * current_total_lamports_i / current_supply_i)

cumulative_jitosol_assigned += leg_input_i
cumulative_fee_units += fee_i
cumulative_burn_units += burn_i
cumulative_delegated_native += observed_delegated_native_i
```

The program rejects caller-selected amounts and maintains
`cumulative_jitosol_assigned <= fixed_round_jitosol_target`. Fees and floors are
calculated per SPL call, never once over an aggregate as if one validator held
the target. Beneficiary funding uses reconciled finalized native SOL, excluding
recovered rent, current-round-ineligible cooldown rewards and the protected
Stake-excess reserve. The resulting NET is allocated proportionally against the
frozen outgoing obligations and capped by the fixed outgoing gross allocation.

Settlement requires:

```text
cumulative_jitosol_assigned == fixed_round_jitosol_target
successful_leg_count == finalized_leg_count
all successful stake accounts are finalized
fixed escrow and cumulative accounting reconcile
```

---

## 10. SOL-to-JitoSOL compounding

### 10.1 Priority order

After a completed distribution:

1. preserve only technical rent/operational lamports;
2. retain any SOL explicitly required for already-recorded liabilities;
3. deposit eligible principal SOL directly into Jito's stake pool;
4. receive JitoSOL into the PIV principal token vault;
5. update accounting from actual token output.

### 10.2 Recyclable operational rent reserve

PIV1 maintains a small permanent operational SOL reserve that is excluded from protected principal, yield, beneficiary allocations, and pending contributions.

Its only intended purpose is to pre-fund rent-exempt temporary stake and leg
metadata accounts required by the Jito delayed-withdrawal lifecycle. When each
temporary account closes, its recovered rent lamports return to this operational
reserve and may fund later legs.

The reserve is not an economic liquidity buffer and must never be used to increase a beneficiary payment. Its exact required size is measured from current cluster rules during integration testing rather than hardcoded from assumptions.

### 10.3 Separate instruction option

For safety and compute simplicity, `stake_pending_sol` may be a separate permissionless instruction rather than part of finalization.

This instruction:

- validates current official Jito accounts;
- never stakes SOL reserved for an active distribution or KIF liability;
- uses exact balance deltas;
- records actual JitoSOL received;
- leaves the caller as fee payer.

This separation is recommended unless prototype evidence shows the combined transaction is comfortably safe.

---

## 11. KIF guardian system

### 11.1 Membership

Six guardians correspond to six multisig members/keys. The D-116 governance
goal gives each guardian Initiate, Vote and Execute permissions on the actual
Squads multisig for legitimate governance actions. Execution remains subject
to four-of-six approval, canonical Vault 0 and the checks of the specific
action. There is no mandatory public timelock or monthly governance proposal.

Initially, the founder may control all six wallets. This is operational key separation, not decentralization. Later, public keys are rotated to independent people/entities.

Private keys are never transferred. Each future guardian creates a fresh wallet and provides only its public key. Squads replaces the old member address by approved 4-of-6 configuration change.

The normal KIF rules apply from the first period, including to any
founder-controlled guardian keys. The expansion of KIF remains open.

### 11.2 Activity

The KIF period is exactly 2,592,000 seconds (30 days). Configuration stores an
anchor timestamp, and the program derives a monotonic period ID from Solana
Clock `unix_timestamp`. Periods are half-open:

```text
period_seconds = 2_592_000
require unix_timestamp >= configured_anchor_timestamp
period_id = floor(
  (unix_timestamp - configured_anchor_timestamp) / period_seconds
)
period_start = configured_anchor_timestamp + period_id * period_seconds
period_end = period_start + period_seconds
period_start <= unix_timestamp < period_end
```

For the first production release, an authenticated signed
`guardian_heartbeat` marks the signing guardian active for the execution period.
The handler authenticates the current synchronized PIV1 registry and Squads
membership and records the period derived from runtime Clock. Only the selected
guardian's `last_active_period` is updated. Repeated heartbeats within the same
period leave eligibility unchanged. Activity recorded before a distribution
snapshot enters that snapshot. Earned liabilities and existing snapshots
remain intact.

Squads votes confer no KIF activity. The guardian needs only the heartbeat to
qualify for the execution period. [D-116 and release evidence](PIV1_2026_11_19_TESTNET_BUILD.md#kif-heartbeat-and-claims)

### 11.3 Allocation when at least one guardian is active

The full available KIF allocation is divided equally among active guardians.

```text
kif_available = current net KIF allocation + approved prior carry
per_guardian = floor(kif_available / active_guardian_count)
credited = per_guardian * active_guardian_count
kif_rounding_remainder = kif_available - credited
```

- inactive guardians receive zero;
- no retroactive catch-up;
- rewards are credited to claimable balances;
- guardians may accumulate balances before claiming;
- division is floored;
- `kif_rounding_remainder = kif_available - credited` remains in
  `KifSolVault` as explicit collective carry for a later allocation;
- no remainder goes preferentially to a guardian, HTFP, Team Owner, an
  arbitrary recipient, or ordinary principal.

### 11.4 Allocation when zero guardians are active

Let `available_kif` be the current cycle's net KIF allocation plus all approved
prior KIF carry. The confirmed implementation is:

- `compound_from_kif = floor(available_kif / 2)`;
- `kif_carry_next = available_kif - compound_from_kif`.

The compounded half permanently increases protected principal. The carried half
remains a collective KIF carry. Apply the same rule again to the complete
available pool in every successive zero-active period; the carry is never an
individual inactive-guardian claim.

### 11.5 Claims

`claim_kif`:

- requires the guardian key recorded in the earned reward as a runtime signer and pays that SAME address (D-061); no alternate payout/delegation registry exists;
- does not permit an arbitrary caller to select a destination;
- remains allowed while the global emergency pause is active;
- pays only the guardian's already-earned recorded claimable balance;
- uses only the separately isolated `KifSolVault`;
- cannot exceed the guardian's stored claimable balance or the global KIF claim liability;
- deducts the same claimed amount exactly once from the guardian's claimable balance and the global KIF claim liability;
- uses checks-effects-interactions ordering;
- cannot modify activity history;
- cannot claim another guardian's balance;
- cannot create rewards, change eligibility or historical accounting, modify an active distribution, reduce the protected HWM, or consume principal, pending contributions, distribution escrow, or operational rent; and
- rejects overclaim, replay, wrong guardian, wrong destination, wrong vault, liability mismatch, insufficient vault balance, and arithmetic failure atomically.

The receiving guardian may be a normal wallet, a program-owned account with data,
or an eligible PDA signing through its deriving program's `invoke_signed` CPI.
Receiver ownership/data are not an admission policy; the exact owner, data and
permitted balance/liability deltas must remain unchanged except for the payment.
A heartbeat records presence only: it creates and pays no reward. Settlement
records earned liabilities, then independent claims pay them. The outer fee payer
or human initiator is not the guardian identity. Approved membership replacement
and PIV synchronization preserve old earned records and prepared snapshots for
their original keys; new identities receive no old debt or retroactive activity.

Vault isolation intentionally limits any future claim-path exposure to existing
KIF liabilities and does not authorize access to other PIV1 funds. The
`claim_kif` instruction ABI and runtime-ID native entrypoint are technically
validated and founder-accepted within D-027, with strict five-account routing,
trusted Rent acquisition, stable errors and a factual success event. It calls the fixed
System-transfer execution path. Historical Task 2.14 local SBF evidence includes
actual local Runtime Rent/System CPI and claim regressions on that artifact;
synthetic state does not prove initialization, signatures, Bank rollback or
public deployment. Task 2.28 current source passed 469 host tests +1 doctest/eight gates and
strict SBF compilation; its current artifact passed 24 local SBF tests/70 cases
for dispatched claim/pending paths only, with complete account evidence. See the
[Task 2.14 report](TASK_2_14_RUNTIME_PENDING_RECONCILIATION.md) and
[current checkpoint](PIV1_PILOT_STATE.md). Global pause continues to block every
Task 1.3 distribution-economic transition; K-012 creates only this isolated claim
exception.

---

## 12. Governance and upgrade authority

### 12.1 Multisig

Preferred implementation: Squads.

Configuration:

- six members;
- threshold four;
- no single-member bypass;
- program upgrade authority held by the Squads-controlled authority;
- recipient changes and pause calls executed through approved multisig transactions.

### 12.2 Full authority

Four of six guardians may approve a complete program upgrade. This is an explicit founder decision.

Consequences that must be documented publicly:

- 4/6 can alter economic rules;
- 4/6 can alter destinations;
- 4/6 can alter migration logic;
- 4/6 can theoretically introduce malicious behavior.

Security therefore depends on key custody, member independence, review discipline, and transparent code publication in addition to on-chain code.

### 12.3 Pause

An explicit pause instruction is included because deploying an upgrade is slower than activating a circuit breaker.

Pause blocks:

- new distribution snapshots;
- new Jito deposits;
- new delayed withdrawals;
- finalizations;
- migrations;
- other state-changing economic operations designated in the final threat model.

Direct incoming transfers may still occur and must remain reconcilable.

### 12.4 Address-based external SOL recipients

D-061 replaces recipient-specific Squads/type restrictions with two independent,
governance-configured public-key destinations: HTFP SOL vault and Team
Owner/HTFPO pool. HTFPO means the future HTFP Owner component, separate from
$HTFP; no token implementation or broad renaming is implied. Authenticated4-of-6
initialization/replacement binds the exact full instruction and destination keys.
Permissionless prepare/settle callers cannot choose or redirect them.

Existing Squads vaults, ordinary wallets, pre-funded System-owned PDAs before
their future program exists, and program-owned accounts with nonempty data are
supported as authorized native-SOL destinations. PIV1 imposes no recipient-only
membership/vault-index derivation, owner/data schema, on-curve or deployed-program
requirement. It performs no receiver CPI, signature request, initialization,
reassignment or closure and does not interpret downstream data. Native delivery
does not update a future redemption/staking ledger.

Keep exact configured/frozen address equality, writable/runtime requirements,
protected PIV1 source/custody/state isolation, checked amounts, fixed System CPI,
intra-payment owner/data/lamport integrity, atomic errors and replay protection.
PIV1-owned internal accounts remain protected state, including retired reward
records not present in current role lists; they cannot masquerade as external
recipients. This internal exclusion imposes no fixed EXTERNAL receiver owner/type.
A round pays its frozen old recipients even after an authorized replacement;
later preparation freezes the new Config keys. Receiver owner/data/balance changes
between transactions do not revoke its authorized address. Runtime non-writable
or underfunded-first-credit failures remain real constraints, not new PIV1 types
or automatic rent subsidies. No null, invented or substituted destination is valid.

PIV1 may precede the HTFP/HTFPO applications. Future Testnet staging and exact
external prefunding are recorded in the existing startup release plan; IDs/seeds
remain unselected until explicitly recorded. Receiving SOL does not implement
those applications, and funds at their PDAs may remain inaccessible until a
compatible program is deployed. Future receiver-side spending must satisfy13.13.

---

## 13. Confirmed production account model

The account roles and custody topology are confirmed. Phase 1 must still define
versioned bounded field layouts, exact account sizes, bumps, rent, and safe close
behavior without changing these roles.

### 13.1 `PivConfig` PDA

Stores:

- version;
- bump;
- paused flag;
- Jito cluster configuration references;
- JitoSOL mint;
- PrincipalJitoVault and PendingJitoVault;
- PendingSolVault and PrincipalSolQueue;
- OperationalSolVault, DistributionEscrow, and KifSolVault;
- recipient addresses;
- split constants;
- minimum interval;
- last prepared timestamp;
- next distribution sequence;
- current distribution state reference;
- protected principal lamports;
- relevant accounting totals;
- slippage tolerance constrained to 0–1 bps under an immutable 1-bps hard cap;
- KIF anchor timestamp and fixed 2,592,000-second period configuration;
- guardian registry reference;
- reserved future-migration fields.

### 13.2 `PrincipalJitoVault`

Distinct PIV1-derived account-address PDA initialized as a 165-byte legacy SPL
Token account. The legacy Token Program owns the initialized account; it is
bound to official JitoSOL and records `PivAuthority` as decoded token authority.
It is not an ATA.

### 13.3 `PendingJitoVault`

Different PIV1-derived account-address PDA, also initialized as a 165-byte
legacy SPL Token account owned by the legacy Token Program, bound to official
JitoSOL, controlled by `PivAuthority`, and not an ATA. It receives unreconciled
JitoSOL contributions. Physical and ledger separation from principal is
mandatory.

### 13.4 `PendingSolVault`

Empty-data System-owned PIV1 PDA receiving SOL contributions pending
reconciliation. Its rent floor is excluded from economics.

### 13.5 `PrincipalSolQueue`

Empty-data System-owned PIV1 PDA holding reconciled principal SOL until a later
protected direct Jito deposit. It cannot fund beneficiaries outside fixed round
accounting.

### 13.6 `OperationalSolVault`

Empty-data System-owned PIV1 PDA holding only the permanent operational reserve
and per-leg rent advances. Its rent floor and balance are excluded from
principal, yield, contributions, distributions, and KIF liabilities.

### 13.7 `DistributionEscrow`

Empty-data System-owned PIV1 PDA holding liquid SOL assigned to the active
distribution. Its rent floor is excluded and beneficiaries are paid only by the
atomic settlement boundary.

### 13.8 `KifSolVault`

Empty-data System-owned PIV1 PDA backing aggregate guardian claims and explicit
KIF carry. It is never mixed with principal, pending contributions, operational
rent, or beneficiary funds.

### 13.9 `ActiveDistribution` PDA

One reusable bounded header and one active sequence at a time. It stores no
unbounded leg vector. It proves:

- sequence ID;
- state enum;
- prepared timestamp/slot/epoch;
- old protected principal;
- historical principal token amount/value inputs;
- gross yield;
- gross allocations;
- pending SOL used;
- fixed total JitoSOL input target;
- snapshot technical leg-input floor, maximum useful-leg bound, and the
  conservative split-round native floor;
- cumulative assigned JitoSOL input, withdrawal fees, burned pool tokens,
  expected/delegated native output, finalized SOL, recovered rent, and cooldown
  rewards/losses;
- next leg index, successful and finalized leg counts, target-assigned and
  all-finalized flags;
- fixed gross beneficiary obligations, stored slippage/HWM bounds, and actual
  net SOL;
- active KIF guardian bitmap or immutable eligibility snapshot;
- KIF carry inputs;
- final payment/accounting flags.

### 13.10 `WithdrawalLeg` and `WithdrawalStake`

For each successful leg index in the active sequence:

```text
WithdrawalLeg:   ["withdrawal-leg", sequence_le_u64, leg_index]
WithdrawalStake: ["withdrawal-stake", sequence_le_u64, leg_index]
```

`WithdrawalLeg` is temporary bounded PIV1-owned metadata recording candidate,
epoch, exact input, fee, burn, delegated output, both rent advances, slippage,
and finalized/replay state. `WithdrawalStake` is the temporary Stake
Program-owned destination for that one SPL withdrawal. `PivAuthority` is both
staker and withdrawer. Exact derivation and full lifecycle were proven for one
stake leg on public Testnet; the multi-leg cumulative orchestration remains a
confirmed architecture requirement to implement and test later.

### 13.11 `GuardianRegistry` PDA

Stores six guardian public keys and KIF timing configuration, or mirrors the Squads member set through an explicit synchronized configuration.

Do not assume the PIV program can cheaply query arbitrary Squads state without validating the integration. It may be safer to store guardian keys in PIV config and require 4/6-authorized updates.

### 13.12 `GuardianReward` PDAs

One account per guardian storing:

- guardian pubkey;
- last active period;
- claimable lamports;
- cumulative earned;
- cumulative claimed;
- bump/version.

Six fixed accounts are acceptable and avoid loops over an unbounded holder set.


### 13.13 Existing rent protection and future receiver funding

Rent means the trusted runtime rent-exempt minimum for authenticated allocated
data length, via the existing checked `accounts::rent_floor`/size helpers. It is
not a universal SOL amount, maximum/historical rent watermark, extra locked
account or new economic reserve. Preserve current rent-rate-change handling and
previous classifications; D-061 introduces no rent engine, registry or resizing.

Ordinary movements preserve each permanent PIV-owned custody/state account's
current required floor AND all protected principal/liabilities. More SOL or more
distributions does not grow its data: bounded fixed state and separate temporary
accounts remain. An economically empty permanent vault may retain only its rent;
normal distribution cannot consume that floor or close the vault. Temporary
withdrawal Stake/metadata accounts retain their authorized close/recovery
lifecycle: original rent returns to the operational category, separately from
actual stake proceeds, cooldown rewards/losses and yield. Do not lock temporary
rent permanently or reclassify its return as income.

Future HTFP/HTFPO spending must preserve its own required rent and liabilities.
Prefer fixed-size SOL custody separated from scalable user/state records where
appropriate; their final layouts and per-user payers remain OPEN product choices.
PIV1 neither implements nor polices their later spending. Personal KIF wallets
have no new PIV1-imposed permanent minimum balance.

Any necessary FUTURE initialization/migration/resize must identify old/new size,
trusted required rent, exact operational shortfall and an explicitly authorized
external payer/budget; fund additional non-economic rent before or atomically
with allocation. Preserve all previous economic balances/liabilities: sufficient
total SOL does not authorize relabeling principal/rewards as rent. Without funding
and authority, do not resize. No automatic shared-wallet debit, refill daemon,
beneficiary/KIF charge or live resize is authorized. For a new receiver containing
only authenticated operational prefunding, external funding is
`max(required_minimum - existing_operational_prefunding, 0)` plus authorized fees.
If received SOL already includes beneficiary money/liabilities, preserve those
amounts and calculate the operational shortfall separately. Provision before a
tiny first payment would otherwise fail native rent rules; no PIV1 top-up subsidy.

---

## 14. Confirmed instruction roles

Final naming may change.

### Initialization and governance

- `initialize_piv1`
- `pause`
- `unpause`
- `update_recipients`
- `update_guardian_set`
- `update_jito_config` or migration-specific instructions
- optional `migrate_state_version`

### Deposits and staking

- `deposit_sol`
- `deposit_jitosol`
- `reconcile_untracked_balances`
- `stake_pending_sol`

### Distribution lifecycle

- `prepare_distribution`
- `initiate_withdrawal_leg`
- optional `deactivate_withdrawal_stake`
- `finalize_withdrawal_leg`
- `settle_distribution`
- `integrate_pending`
- optional permissionless `close_distribution_accounts`

### KIF

- `guardian_heartbeat`
- `claim_kif`

Every instruction needs explicit account constraints, owner checks, mint checks, PDA seed checks, replay protection, state-transition checks, and events.

---

## 15. Events

Recommended events:

- `PivInitialized`
- `SolContribution`
- `JitoSolContribution`
- `UntrackedBalanceReconciled`
- `PendingSolStaked`
- `DistributionPrepared`
- `DelayedWithdrawalInitiated`
- `WithdrawalLegInitiated`
- `WithdrawalLegFinalized`
- `WithdrawalReady`
- `DistributionFinalized`
- `GuardianHeartbeat`
- `KifRewardsCredited`
- `KifClaimed`
- `PauseChanged`
- `RecipientsUpdated`
- `GuardianSetUpdated`
- `StrategyConfigUpdated`

Events must never be the sole source of accounting truth; on-chain state remains authoritative.

---

## 16. Required invariants

1. No normal instruction permits a contributor to withdraw a deposit.
2. Outgoing value never exceeds conservatively calculated yield assigned to outgoing shares.
3. The 19.5% compound allocation is never used to pay Jito withdrawal costs.
4. Solana network fees are never reimbursed by PIV1.
5. Pending contributions are never misclassified as historical yield.
6. Contributions received during an active distribution do not alter fixed obligations.
7. Protected principal high-water mark never decreases through normal distribution logic.
8. A recovery from loss below the high-water mark is not yield.
9. At most one distribution is active.
10. A `(distribution sequence, leg index)` cannot be initiated or finalized twice, and a failed attempt consumes no index or cumulative capacity.
11. A distribution cannot be finalized twice.
12. HTFP and Team Owner recipients cannot be supplied arbitrarily by a permissionless caller.
13. KIF eligibility is fixed for the relevant cycle before rewards are credited.
14. Inactive guardians receive zero for inactive periods.
15. Claims cannot exceed claimable balances.
16. All divisions floor; all additions/multiplications use checked arithmetic.
17. Protocol accounts, mints, programs, owners, and PDAs are validated against configured values.
18. Pause does not create a withdrawal path.
19. Direct/unexpected balance increases remain recoverable as contributions.
20. Temporary-account rent recovery cannot be mistaken for yield or sent to an unauthorized recipient.
21. Cumulative JitoSOL input never exceeds the fixed round target, each successful leg uses maximum safe supplied-source fill or the verified deterministic D-113 cut, and the target is exactly assigned before leg initiation closes.
22. Settlement is impossible until successful and finalized leg counts match, every successful stake leg is closed, and escrow plus cumulative accounting reconcile.
23. Per-leg fees, burn, floors, output, rent, rewards/losses, and metadata-rent recovery are accounted separately before checked accumulation.

---

## 17. Threat model summary

### External protocol risks

- Jito/SPL stake-pool bug or exploit;
- Jito program/account upgrade or deprecation;
- incorrect official accounts supplied to CPI;
- delayed withdrawal behavior changes;
- fee changes;
- stake-account state delays;
- validator-source capacity changes and fragmented multi-leg cooldowns;
- catastrophic JitoSOL loss.

Mitigation:

- official account validation;
- pinned/tested integrations;
- complete 4/6 upgrade authority;
- pause;
- open-source review;
- migration capability through upgrades;
- high-water mark.

### Accounting risks

- deposit counted as yield;
- yield counted twice;
- distribution finalized twice;
- pending deposit races;
- integer overflow;
- wrong exchange-rate direction;
- protocol fee charged to principal;
- rent balance treated as economic value.
- per-leg fee rounding incorrectly modeled as one aggregate fee;
- caller-created micro-leg or rent-drain attempts;

Mitigation:

- physically separated queues/escrows;
- explicit state machine;
- property tests;
- conservative floors;
- sequence IDs;
- balance-delta assertions;
- checked math.

### Governance risks

- founder controls all six keys initially;
- four compromised keys can upgrade the program;
- seed loss;
- malicious recipient change;
- accidental upgrade.

Mitigation:

- separate dedicated wallets;
- later distribution to independent guardians;
- hardware wallets when possible;
- Git/build verification;
- code review before upgrades;
- transaction descriptions and account decoding;
- public source and upgrade history.

### Operational risks

- VPS compromise;
- secret leakage;
- dependency supply-chain attack;
- wrong cluster or Program ID;
- stale Jito addresses;
- RPC inconsistency.

Mitigation:

- no mainnet seeds on VPS;
- pinned lockfiles/toolchains;
- minimal privileges;
- Git commits/checkpoints;
- cluster-genesis verification;
- official-address revalidation;
- reproducible builds;
- separate deployment/signing process.

---

## 18. Testing requirements

### 18.1 Pure math tests

- exact split examples;
- all rounding boundaries;
- 0/1 lamport cases;
- maximum supported values;
- checked overflow failures;
- high-water mark loss/recovery;
- protocol fee allocation;
- KIF 1-6 active guardians;
- zero active guardians across repeated periods;
- carry and dust.

### 18.2 Property tests/fuzzing

Properties:

- no outgoing amount exceeds gross yield;
- principal never decreases in normal positive-yield distribution accounting;
- deposits never decrease principal;
- inactive guardian reward is always zero;
- sum of credited/transferred/retained values never exceeds available value;
- arbitrary instruction order cannot finalize twice;
- random direct-balance changes cannot become historical yield.

### 18.3 Local integration tests

Use a controllable mock stake pool/adapter capable of:

- increasing exchange rate;
- decreasing exchange rate;
- charging configurable fees;
- delayed withdrawal states;
- failed CPI;
- exact and insufficient liquidity;
- minimum withdrawal failures;
- delayed epoch advancement.
- multiple source capacities and partial target assignment;
- independently delayed leg finalization;
- operational-rent exhaustion and later replenishment.

Test:

- SOL deposit;
- JitoSOL deposit;
- direct/untracked transfers;
- 10-day timing;
- prepare/finalize;
- pending deposits during active cycle;
- pause/unpause;
- recipient update;
- guardian rotation;
- claims;
- retries after failure.
- maximum-safe per-candidate fill, D-113 preference exhaustion and exact cumulative target;
- candidate failure or epoch change after partial assignment;
- different inactivity and finalization epochs across legs;
- repeated zero-active KIF carry and active-guardian remainder carry.

### 18.4 Testnet integration tests

Use the current official Jito Testnet program, stake pool, and mint only after revalidation.

Required demonstrations:

- direct SOL deposit into Jito Testnet pool;
- JitoSOL received by PDA-controlled account;
- official exchange-rate reading;
- delayed withdrawal initiation;
- stake-account authority correctness;
- deactivation and epoch wait;
- final SOL withdrawal;
- atomic final distribution;
- account closure/rent recovery;
- multiple cycles;
- pause during each lifecycle state.

### 18.5 Security/adversarial review

- substitute fake Jito program;
- substitute fake mint;
- fake stake pool;
- fake recipient;
- fake guardian;
- replay old distribution;
- double finalize;
- duplicate, skipped, reused, and out-of-order leg indices;
- settlement before exact target assignment or complete leg finalization;
- API-preferred versus technically safe non-API candidate behavior;
- metadata/stake-PDA replay and rent-drain attempts;
- direct-transfer race;
- stake account with wrong authority;
- wrong epoch/readiness claim;
- malicious remaining accounts;
- account close/redirection attempt;
- upgrade/config authority mismatch.

---

## 19. Development environment recommendation

### 19.1 VPS

Use the Linux VPS as the primary development environment.

Reasons:

- native Linux toolchain for Rust, Solana, Anchor, Node, and test validators;
- persistent repository and build cache;
- Codex CLI can inspect/edit/run the repository directly;
- easier repeatable automation and long test runs;
- Git history remains centralized.

### 19.2 Local computer

Use the local computer for:

- wallet interactions;
- guardian hardware-wallet setup;
- final transaction review;
- UI/browser testing;
- mainnet signing and Squads approval where practical.

### 19.3 Secret boundary

Allowed on VPS:

- disposable localnet keys;
- disposable Testnet keys;
- public addresses;
- non-secret RPC URLs where acceptable.

Forbidden on VPS/repository/Codex prompts:

- guardian seed phrases;
- mainnet treasury seed phrases;
- private keys controlling real funds;
- unencrypted backup phrases;
- production secrets.

---

## 20. Repository structure

Recommended initial structure:

```text
piv1/
├── AGENTS.md
├── Anchor.toml
├── Cargo.toml
├── Cargo.lock
├── package.json
├── pnpm-lock.yaml or yarn.lock
├── tsconfig.json
├── rust-toolchain.toml
├── programs/
│   └── piv1/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── constants.rs
│           ├── errors.rs
│           ├── events.rs
│           ├── math.rs
│           ├── state/
│           │   ├── mod.rs
│           │   ├── config.rs
│           │   ├── distribution.rs
│           │   └── guardian.rs
│           ├── instructions/
│           │   ├── mod.rs
│           │   ├── initialize.rs
│           │   ├── deposit_sol.rs
│           │   ├── deposit_jitosol.rs
│           │   ├── stake_pending_sol.rs
│           │   ├── prepare_distribution.rs
│           │   ├── initiate_withdrawal_leg.rs
│           │   ├── finalize_withdrawal_leg.rs
│           │   ├── settle_distribution.rs
│           │   ├── integrate_pending.rs
│           │   ├── guardian_heartbeat.rs
│           │   ├── claim_kif.rs
│           │   ├── pause.rs
│           │   └── update_config.rs
│           └── integrations/
│               ├── mod.rs
│               ├── stake_pool.rs
│               └── jito.rs
├── crates/
│   └── piv1-math/
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── adversarial/
│   └── fixtures/
├── clients/
│   └── cli/
├── scripts/
│   ├── setup-localnet.sh
│   ├── deploy-testnet.sh
│   ├── verify-build.sh
│   └── inspect-accounts.sh
├── docs/
│   ├── PIV1_MASTER_SPEC.md
│   ├── PIV1_DECISIONS.md
│   ├── PIV1_INVARIANTS.md
│   ├── PIV1_THREAT_MODEL.md
│   ├── PIV1_TEST_PLAN.md
│   ├── PIV1_TESTNET_RUNBOOK.md
│   └── PIV1_MAINNET_CHECKLIST.md
└── .github/
    └── workflows/
        ├── ci.yml
        └── reproducible-build.yml
```

The exact structure may evolve, but a one-file program is explicitly unacceptable.

---

## 21. Phased delivery plan

### Phase 0 - Environment and protocol validation

**COMPLETE / FOUNDER-ACCEPTED on 2026-08-30.** No product code was created.

- inventory VPS;
- initialize private Git repository;
- pin toolchain versions;
- verify official Jito Mainnet/Testnet accounts;
- inspect Jito reference implementation and SPL stake-pool source;
- prove direct deposit/withdraw transactions manually on Testnet;
- measure technical withdrawal minimum;
- determine PDA stake-account creation/authority method;
- document findings and conflicts.

Gate: **SATISFIED.** The founder accepted the report, seven schema decisions,
the corrected dual-token-vault topology, and scalable multi-validator V1
withdrawals. The one-leg custody lifecycle is live-tested; multi-leg
orchestration is architecture-confirmed and not yet live-tested.

### Phase 1 - Specification-as-code foundations

Tasks 1.1-1.4 and the complete Phase 1 specification-as-code foundation are
**COMPLETE / FOUNDER-ACCEPTED**. The accepted Task 1.4 implementation commit is
`06c39429f3237f6974e21217670c3f0d30b0a571`.

- repository scaffold;
- AGENTS.md;
- math crate;
- state enums and account schemas;
- no Jito CPI yet;
- unit/property tests.

Gate: **SATISFIED.** Invariants and tests pass. The acceptance is AI-assisted
and is not a professional independent audit. It does not replace later handler,
CPI, localnet, external-account, Testnet, or Mainnet validation.

### Phase 2 - Mock localnet PIV

Status: **IN PROGRESS**. Task 2.1's narrow deterministic stake-pool interface,
fixed-capacity host-only mock, and deterministic tests are **COMPLETE /
FOUNDER-ACCEPTED** at initial implementation commit
`33b1e539f969432f82635d1ca76c59d89f0ec233` and final corrected tip
`cb90d468eff4dce60552ba15b2b267b364a47827`. The accepted mock does not
establish exact SPL/Jito behavior; the collision-safe account-derived snapshot
identity and real-protocol mappings remain Phase-3-provisional. Task 2.2's pure
contribution-intake, pending-vault reconciliation, fixed-size host custody mock,
and recorded deterministic evidence are **COMPLETE / FOUNDER-ACCEPTED** at
implementation commit `e3233b96b533a620e8037d5231baede10877217f`.
Those accepted scopes remain unchanged. Tasks 2.3–2.19 are **COMPLETE /
FOUNDER-ACCEPTED** under D-027, with pure/host models, authenticated accounts and
state persistence, two narrow runtime instruction paths, and library prerequisites
for Squads authorization, genesis preparation and Jito identity. Root executed
468 host tests +1 doctest/eight gates for Task 2.26, retained with all 92 inputs
unchanged in Task 2.27. Root and writer each executed 15 Node tests and eight old/
sixteen new transport report cases in Task 2.27; the old CLI is byte-identical. Historical Task 2.14
passed 24 local SBF tests/70 cases on its earlier claim/pending artifact. Task 2.28
refreshed current SBF compilation and the same 24 tests/70 cases on the new artifact;
that task did not execute undispatched library additions. Task 2.32 now adds
bounded full-initialization probe execution, with the limitations above. Operational funding
provenance, native initializer integration, production protocol CPI and remaining lifecycle/governance handlers are deferred.
See the [integration review](PIV1_INTEGRATION_REVIEW_2_3_TO_2_19.md) and
[PIV1_PILOT_STATE.md](PIV1_PILOT_STATE.md) for exact supported boundaries and the
next dependency under D-026. D-027 records explicit bounded milestone acceptance;
the milestone fast-forward is published to main. Tasks 2.20–2.23 are
TECHNICALLY VALIDATED / FOUNDER-AUTHORIZED MAIN INTEGRATION under D-028:
[preflight](TASK_2_20_GENESIS_ACCOUNT_PREFLIGHT.md),
[allocation](TASK_2_21_GENESIS_ACCOUNT_ALLOCATION.md),
[same-call initialization](TASK_2_22_GENESIS_ACCOUNT_INITIALIZATION.md) and
[unsigned transport validation](TASK_2_23_GENESIS_TRANSPORT.md).
D-028 changes publication authority only. Task 2.24 is TECHNICALLY VALIDATED /
PENDING FOUNDER ACCEPTANCE on integration: a distinct same-call path moves only
native excess from still-empty System-owned Token target PDAs into PendingSol
before allocation/ownership changes. All original rent obligations remain funded
by the external payer; subsequent authenticated reconciliation recognizes the
pending balance once without initial history. See [Task 2.24](TASK_2_24_GENESIS_TOKEN_PREFUND_NORMALIZATION.md).
[Task 2.25](TASK_2_25_GENESIS_RECIPIENT_PREFLIGHT.md) separately verifies the two
approved recipient keys as funded empty System vault PDAs of the same freshly
authenticated governance multisig. It is TECHNICALLY VALIDATED / PENDING FOUNDER
ACCEPTANCE on integration, read-only, and preserves existing APIs/model bytes.
This identity observation does not prove exclusive four-of-six spending, absence
of delegated spending limits/stale transactions or live deployed-artifact control.
[Task 2.26](TASK_2_26_RECIPIENT_CHECKED_GENESIS_INITIALIZATION.md) adds a fixed
normalized initialization path using those recipient checks before effects and
exact preservation after every successful System/Token CPI and final completion.
It uses one fresh full preflight, preserves original external rent obligations
and zero initial ledgers, and remains TECHNICALLY VALIDATED / PENDING FOUNDER
ACCEPTANCE on integration. Existing profiles and model/schema/native dispatch
are preserved; additive library error variants are documented. Its complete
35/34-account topology now has bounded unsigned host packet evidence in
[Task 2.27](TASK_2_27_RECIPIENT_CHECKED_GENESIS_TRANSPORT.md), also TECHNICALLY
VALIDATED / PENDING FOUNDER ACCEPTANCE on integration. The selected profile
preserves the old template and measures buffered creation and v0 execution with
a synthetic 16-target lookup table. Neither signatures nor the actual transport
lifecycle or current runtime execution are proved.
Later donations to already Token-owned accounts remain unsupported. Operational
funding provenance, complete recipient control, native initializer integration,
actual transport execution and failed-CPI/resource-boundary atomicity remain
separate. Task 2.32 adds the bounded complete-initialization runtime evidence
described above; it does not establish live readiness. D-029 supersedes these
historical integration-only publication limits for reviewed Tasks 2.24–2.32,
without broader founder acceptance or economic changes.

- mock stake pool/adapter;
- deposits;
- accounting;
- distribution state machine;
- KIF;
- pause/config;
- adversarial tests.

Gate: full local suite and state-machine review.

### Phase 3 - Real SPL/Jito adapter

- direct SOL deposit;
- JitoSOL vaults;
- official exchange-rate reading;
- delayed withdrawal account lifecycle;
- integration behind stable internal interface.

Gate: local cloned-program tests plus code review.

### Phase 4 - Testnet

- deploy PIV1 Testnet;
- use official current Jito Testnet deployment;
- execute complete cycles;
- verify events/accounting;
- CLI and runbook;
- failure/retry tests.

Gate: Testnet validation report.

### Phase 5 - Security hardening

- independent AI review sessions;
- community review where possible;
- fuzz/property expansion;
- dependency audit;
- reproducible build;
- security.txt;
- verified build process;
- Squads dry run.

Gate: no unresolved critical/high issues.

### Phase 6 - Mainnet preparation

- create six guardian wallets securely;
- create 4/6 Squads multisig;
- create temporary HTFP and Team Owner treasuries;
- verify all addresses multiple times;
- set final constants;
- prepare deterministic deployment artifacts;
- deploy with founder approval;
- transfer upgrade authority to Squads;
- verify deployed binary against source;
- publish source;
- deposit approximately 1-2 SOL only after checks.

Gate: explicit founder approval at every irreversible step.

---

## 22. Mainnet launch conditions

Mainnet is blocked until all are true:

- all Phase 0-5 gates pass;
- official Jito addresses are reverified;
- Program ID is final;
- six guardian public keys exist and are backed up;
- 4/6 Squads is tested;
- temporary recipient addresses exist and are verified;
- no placeholder/null address remains;
- build is reproducible/verifiable;
- source is ready for publication;
- upgrade authority transfer transaction is reviewed;
- rollback/incident communication plan exists;
- founder explicitly approves deployment;
- founder explicitly approves authority transfer;
- founder explicitly approves first real deposit.

Passing Testnet tests alone is not sufficient authorization for Mainnet.

---

## 23. Public communication constraints

Do not claim:

- guaranteed safety;
- guaranteed perpetual yield;
- guaranteed principal value in fiat terms;
- professional independent audit without one;
- legal or regulatory compliance without qualified review;
- zero risk.

Accurate statements may include:

- principal withdrawals are not available through normal PIV1 instructions;
- code and deployed build are publicly verifiable once published;
- upgrade authority is controlled by a 4/6 multisig;
- JitoSOL introduces external protocol risk;
- yield and timing vary;
- the program has been tested locally/Testnet according to published evidence.

---

## 24. Remaining non-blocking/open items

Phase 0 schema-blocking founder decisions are resolved. Phase 1 must implement
and test the confirmed bounded architecture without inventing launch inputs.

Items intentionally deferred to implementation, later configuration, or
launch authorization:

1. future instruction-handler validation of official external accounts,
   sysvars, ownership, balances, and protocol-derived inputs;
2. production CU, transaction-size, loaded-data, and rent measurements for a
   withdrawal leg and settlement;
3. local adapter/CPI multi-leg orchestration and later Testnet tests beyond the
   completed pure state-model property/adversarial suite;
4. exact acronym expansion for KIF;
5. final Program ID;
6. final six guardian public keys;
7. final temporary recipient addresses;
8. any separately justified future toolchain/dependency update.

No economic maximum distribution size, caller reward, per-leg guardian approval,
or HTTP API oracle is inferred. Task 1.1 is COMPLETE / FOUNDER-ACCEPTED at
implementation commit 1d436570570fc31310e3e5d2c1d4d5e92320c65b.

Task 1.2 is **COMPLETE / FOUNDER-ACCEPTED** at implementation commit
43a3b7497653ff7a246a1e5cf9b760086dd33fcd. Task 1.3 is **COMPLETE /
FOUNDER-ACCEPTED** at final implementation tip
527e381661fe0cfc27e07ad9b44e1601a638ae75; its initial implementation commit is
33978cf3eda918e4c438b80ed0e12a47b8347519. Task 1.4 and the complete Phase 1
foundation are **COMPLETE / FOUNDER-ACCEPTED**; the accepted Task 1.4
implementation commit is `06c39429f3237f6974e21217670c3f0d30b0a571`.
Task 2.1 is **COMPLETE / FOUNDER-ACCEPTED** at initial implementation commit
`33b1e539f969432f82635d1ca76c59d89f0ec233` and final corrected tip
`cb90d468eff4dce60552ba15b2b267b364a47827`; Phase 2 is **IN PROGRESS**. Task
2.2 is **COMPLETE / FOUNDER-ACCEPTED** at implementation commit
`e3233b96b533a620e8037d5231baede10877217f`. The accepted scope is only pure
pending-vault intake/reconciliation and host-only mock evidence.
Tasks 2.3–2.19 are **COMPLETE / FOUNDER-ACCEPTED** within recorded scopes under
D-027 at `d9f3371be6ecb586675e3b38edcc57bd6e9519f8`. The
[integration review](PIV1_INTEGRATION_REVIEW_2_3_TO_2_19.md)
separates current library/runtime reachability from historical evidence and
remaining integration dependencies. The current technical action is recorded in
[PIV1_PILOT_STATE.md](PIV1_PILOT_STATE.md) under D-026; technical progression or
review-PR preparation alone grants no acceptance. D-027 explicitly authorizes
this accepted milestone and necessary acceptance records to fast-forward into
`main`. Root published the milestone fast-forward and verified the remote refs;
separately reviewed documentation commits maintain the acceptance record. The
checkpoint and Git record the current publication identity.

---

## 25. Current official integration references to reverify

Phase 0 validation resolved Testnet as the current officially supported Jito non-Mainnet cluster. Devnet is rejected for Task 0.4 because current official support was not confirmed and its observed pool state was stale. Cluster-specific values are not hardcoded here as timeless truth; the Phase 0 report must retrieve and verify them again before use.

Official source families to use:

- Jito Foundation JitoSOL documentation;
- Jito Preferred Withdraw Validator List API documentation;
- Jito StakeNet/Steward documentation and source for operational context;
- Jito stake/unstake reference repository;
- Solana official program, stake-account, Clock, account, and verified-build documentation;
- SPL Stake Pool source/documentation;
- Anchor official documentation;
- Squads official documentation;
- OpenAI Codex official documentation.

No blog, aggregator, or AI-generated code should override primary-source behavior.


## 26. D111 bounded same-round recovery — PROVISIONAL / TESTNET ONLY

D111 explicitly approves only the bounded conditional-loss accounting and same-round collection/governed resumption implemented in [the versioned recovery addendum](PIV1_BOUNDED_RECOVERY_IMPLEMENTATION.md). It preserves all accepted principal/HWM, contribution, custody, KIF and governance rules. Exact cumulative loss may reduce conditional outgoing under the approved NET formula; Jupiter500bps remains swap-only. New incidents invalidate prior acknowledgements. V3/1199B appends bounded active/completed receipts after the complete V2 prefix; V1/V2 remain compatible. Default builds do not enable the new instructions. This is not accepted Mainnet economic policy, a cancellation/repair mechanism, or live deployment authority. The historical recovery proposal remains unchanged; its implementation approval is D111, distinct from local validation and any later installation approval.
