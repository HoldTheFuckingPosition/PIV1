# M5 Testnet preparation and readiness register

## Grant review checkpoint

CONFIRMED local scope for the exact 891,816-byte Testnet ELF. The delayed route reached Idle and the two governed recovery exits passed in Bank. The public direct-reserve trial has finalized receipts. Public delayed execution is OPEN pending natural yield, cadence, viable source and rent. M4 is **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. M5 overall readiness is **NOT READY**. [Review results and reproducible commands](PIV1_INDEPENDENT_REVIEW.md)

## Direct reserve trial on isolated V2

CONFIRMED completion of the authorized direct reserve Testnet cycle at slot 470669925 with the installed sBPFv3 ELF. The global milestone retains its separate scope. [Public result](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md)

M4 is **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. The founder authorized the 15-bps Testnet trial and its bounded budget. The waiver resolves the gate for this trial. Prior evidence and historical reservations retain their original dates and scopes. M5 global readiness remains open and D-114 remains paused. [Trial, local qualification and limits](PIV1_DIRECT_RESERVE_LOCAL.md)

## D-113 preferred-source qualification — 2026-11-19 UTC

The approved rule is qualified locally for the default and two-feature
Testnet profiles. The default ELF passed the focused SPL/Stake Bank proof
on the realistic list. The Testnet rebuild matched its previously qualified
Bank image. The ordinary and witness-bearing offline encodings passed.
The earlier combined release remains installed on Testnet. The public
delayed lifecycle is pending a naturally eligible route. M4 OPEN_UNWAIVED and
M5/public NOT_READY retain their scopes. [Candidate and installed status](PIV1_PILOT_STATE.md)

## D112 recovery ELF and governed Idle V3 migration FINALIZED — 2026-11-08 UTC

**Installation proven on public Testnet; complete lifecycle/public readiness remain OPEN.** [Actual receipts, hashes, protected rows and budgets](PIV1_D112_INSTALLATION_RESULT.public.json), [restart checkpoint](PIV1_PILOT_STATE.md).997/997Writes/full952664Bfd53; native60312Bextension→actual4of6index7sameProgram upgrade FINALIZED462144383→distinct4of6index8MR03 FINALIZED462144467. Exact active bytes/ProgramData952709/Vault0 unchanged, Bufferclosed/fullrentrefundG0, IdleV3/1199B/preserved paddedV2prefixexceptversion/zero appendedreceipts. Wholemigration780936CU, actualupgrade38976CU. All16protected economic/custody/earnedKIF/completedsummary/cadence predicates reconciled; HWM15000045712/Jito11181318975/native21 unchanged.

D111 local source/Bank/targeted evidence reused; only2focused client cases and two bounded unsigned extension/large-message-creation preflights were new. Initial reader-offset/wire-size refusals and review corrections are retained; no program build or unchanged suite. Exact final clients/package/dependencies independently reviewed; one private-key-protected ordinary send/original/receipt per operation. Source676545312 externalfunding, G0fees5100000/Source5000/mission22585000/135000HOLD/370000reserve/1056640nonce preserved. Parent normal0 STOPPED after completion; D112 fully consumed.

This closes public SAMEProgram installation/extension and governed IdleV3 migration only. It does not prove public recovery collection/resumption/recurrence/conditional-loss completion, a full WA Bank lifecycle, public Jupiter availability/swap or delayed withdrawal. Recovery tests require an actual authenticated eligible incident; current Idle is not one. Local synthetic governance/market limits remain; no fabricated incident or new authority. M4OPEN_UNWAIVED/publicM5NOT_READY and all historical holds/consumed scopes remain; no Mainnet acceptance or main publication.

## Current-state KIF refusals: four public unsigned simulations PASS — 2026-11-08 UTC

**PUBLIC TESTNET RPC SIMULATION — EXPECTED PROGRAM REFUSAL**, not finalized transactions. [Published raw responses, exact messages/privileges and source pins](PIV1_KIF_REFUSAL_SIMULATIONS.public.json); [current checkpoint](PIV1_PILOT_STATE.md). Each independent request reached PIV1 and its intended guard, under sigVerify=false with all-zero signature slots:

| Case | Source-defined expected / actual error | Result / actual simulated CU |
| --- | --- | --- |
| A: stale counter0 versus4688 | StaleKifClaim6004 /6004 | PASS /18201 |
| B:1lamport against zero entitlement | KifClaimExceeded6005 /6005 | PASS /18203 |
| C: wrong earned-owner/destination, correct G0reward | InvalidGuardianSet6067 /6067 | PASS /14863 |
| D: legitimate guardian without compiled signer privilege, separate public payer | MissingGuardianSignature6002 /6002 | PASS /2482 |

Opening461935668→final actual readback461935674: all19 observed accounts unchanged; zero keys/signatures/sends/actual fees/economic effects. Source is PUBLIC metadata/simulation payer only, never key access or real funding. Simulated account poststates are null; raw balance arrays show hypothetical fee deductions, not real debits. Current 047c819b deployment and principal/HWM/cadence preserved; missionfees17480000/headroom15000/HOLD135000/reserve370000/nonce1056640 unchanged. D109/D110 remain consumed. Exact four refusal gaps close only at public RPC-simulation evidence level; pause/replacement/old-earned ownership/collective carry remain OPEN, no cryptographic signature or universal rollback claim. No unchanged suite/build/Jupiter study/M4 retry/Mainnet/main publication.

**HISTORICAL pre-D111/D112 RecoveryRequired clarification (documentation only):** current [finalization/settlement transitions](../programs/piv1/src/state/transitions.rs#L777) record loss/recovery flags and [normal settlement](../programs/piv1/src/settlement_execution.rs#L229)/[integration](../programs/piv1/src/pending_integration_execution.rs#L212) refuse that state; [spec §9.11](PIV1_MASTER_SPEC.md#911-cooldown-rewards-losses-and-rent) preserves the HWM. The governed exit remains unimplemented as recorded in the finite matrix below. [The decision-ready same-round proposal](PIV1_RECOVERY_REQUIRED_EXIT_PROPOSAL.md) now recommends exact transitions, loss treatment and authority, all PROVISIONAL: recovery exit remains **unimplemented and unapproved**. Founder approval is required before implementation; this link grants no recovery/migration/deployment authority or waiver.

## D110 earned KIF claim FINALIZED; remaining-validation inventory — 2026-11-08 UTC

**Execution STOPPED.** ONE earned4688lamport `claim_kif` FINALIZED461930048, signature `2emMHuiJx2zBNoZ9CMxoZweSiJHybW57P8zH7iJ692Ne6Km6WTrZ84pQh4Zr7AUTgzhLyF7REzoDSQsL4XD33rd5`, actual5000fee/71731CU; G0net-312, selected/globalclaimed4688, claimable/liability0, KIFvault650240rent retained. HWM15000045712/Jito11181318975/native21/IdleV2/cadence/custody/governance unchanged. Missionfees17480000/headroom15000,135000UNKNOWN-HOLD/370000reserve/1056640nonce preserved. No Source/funding/new rent/nonce/additional transaction. D110 and D109 consumed; no Mainnet/main-publication authority. [Exact current checkpoint and preserved receipts](PIV1_PILOT_STATE.md); E=`/home/jerem/piv1-pilot-checkpoints/earned-kif-claim-20261108-a/`.

This documentation-only inventory reuses existing records; it creates no new milestone, waiver or live scope. Earlier matrix observations remain historical; later source-bound/public closures control their exact cases.

| Material item / category | Existing exact reference and evidence limit | Smallest next action / required resource or decision |
| --- | --- | --- |
| Demonstrated defects | D102 settlement and D105 integration compute defects were fixed/deployed; their successful public settlement/integration receipts and strict zero-loss restaking are retained in [pilot history](PIV1_PILOT_STATE.md). D110 reveals no new program defect in the tested claim. This is not a claim of defect-free code. | No speculative correction, rebuild or upgrade. Investigate only a concrete new failure. |
| KIF remaining PUBLIC cases | [Master spec §11.5 Claims](PIV1_MASTER_SPEC.md#115-claims), K-012/D061 in [decisions](PIV1_DECISIONS.md), [current refusal evidence](PIV1_KIF_REFUSAL_SIMULATIONS.public.json). D110 closes the finalized positive claim; the four current cases close stale-counter, exhausted-entitlement overclaim, wrong earned owner and missing signer privilege at PUBLIC RPC SIMULATION level only. | Pause combinations, collective carry and old-earned ownership through membership change remain separate; partial-funding overclaim and all signature/rollback scenarios are not inferred. Use eligible state and a distinct exact scope for the next selected case; never replay D110. |
| Hybrid swap missing PUBLIC execution | [D108 design and authentic Bank evidence](PIV1_HYBRID_LIQUIDITY_DESIGN.md), [D109 installed scope](PIV1_HYBRID_TESTNET_UPGRADE_PROPOSAL.md); genuine Jupiter→Manifest→Token execution/rollback/price guard is LOCAL, with synthetic PIV/Clock/ALT. D109 installation/migration and D110 claim do not prove a public swap. | Supported executable external programs, usable Testnet market/route accounts and eligible economics must exist before a distinct public scope; no substitute deployment. No new availability query in this task. |
| External Testnet infrastructure | [Retained post-D109 observation](PIV1_PILOT_STATE.md#post-d109-read-only-readiness-complete-earned-kif-claim-prepared-unsigned), finalized461919014: JUP6 System-owned/nonexecutable/empty; Manifest absent. This is one dated observation, not an eternal availability claim. | Recheck once only when a separately authorized eligible swap test is actually being prepared; waiting for cadence alone cannot supply routers or markets. |
| Time / genuine yield eligibility | Same retained observation: next preparation1794878819 (**17November2026 02:26:59Europe/Paris**), genuine yield76052 at that snapshot, prospective shortfall61221 selects Jupiter below1.5SOL. Native21 is protected principal; no current valuation was attempted for D110. | Observe cadence plus fresh synchronized Jito epoch/accounting and genuine yield at the next distinct preparation scope. No Clock/HWM/yield fabrication. |
| Delayed withdrawal missing PUBLIC full lifecycle | [Test plan M3/M4 rows](PIV1_TEST_PLAN.md), [finite matrix: supported withdrawal source/rent and guardian workflow](#finite-readiness-matrix). Authentic local protected multi-leg lifecycle is bounded evidence; public initiation→cooldown→finalization→settlement remains unproved. Current prospective small shortfall does not select delayed routing. | Eligible delayed-route shortfall, current technical minimum/delegation/rent/source capacity, actual epoch cooldown and fresh funded scope; do not force a fallback or promise a date. |
| Governance / recovery / founder workflow | [Finite matrix: Guardian updates, recovery and founder workflow](#finite-readiness-matrix): local Z/AA2 and unsigned pause/recipient/synchronization packets do not prove all public replacement/pause cases. Existing 4-of-6 upgrades ARE public. Governed recovery exit is documented unimplemented, not a newly observed chain failure. | Target the one missing eligible public case with current guardians and finite budget. RecoveryRequired means STOP/report; any recovery implementation/authority decision must first be explicit. Complete usable founder error/readiness instructions; do not repeat upgrades already proved. |
| M4 unwaived reservation | [Test plan M4 row](PIV1_TEST_PLAN.md), [M4 closure status](PIV1_M4_CLOSURE_STATUS.md): internal-callee failure criterion remains platform-stopped/OPEN_UNWAIVED. Positive lifecycle/AI review does not close it. | Keep disclosed; no inspect/retry/reroute or invented waiver. Resolution/acceptance requires the existing permitted decision process, not this claim. |
| Resources / acceptance / Mainnet boundary | [Technical pilot mandate](PIV1_TECHNICAL_PILOT_MANDATE.md), [D087/D101/D110 decisions](PIV1_DECISIONS.md): founder functional acceptance/public M5 remain OPEN/NOT_READY.15000 mission fee headroom grants no new signature/send rights; old HOLD/reserves stay reserved. Testnet-only hybrid/rounding decisions do not establish accepted Mainnet economics. | Review the exact next scope and verified funding. Obtain separate founder Mainnet/pilot and final economic/authority acceptance where required; no Mainnet operation or automatic promotion. AI review is not a professional audit. |

## Post-D109 observation: next useful test is an earned KIF claim — 2026-11-08 UTC

READ-ONLY COMPLETE/STOPPED; no key/sign/send/fee/test/build. Single finalized**461919014**, Clock/Jito**1082/1082**, genuine yield**76052**, HWM15000045712/principal unchanged. IdleV2 committed outgoing0; prospective outgoing/shortfall**61221→JUPITER**, no pending/carry liquidity,21native principal excluded. Cadence remains**17November2026 02:26:59Paris**. JUP6 nonexecutable/System/empty21000000lamports; Manifestabsent, checked once. Independent G0earned claim**4688** is backed by KIFvault654928/floor650240; unsigned382B packet/onezero-signature, fee5000/no accounts or rent. Minimal future scope1signature/1send/fee<=5000, G0net-312; no execution here or D109 rights reopened. Missionfees17475000/HOLD135000/reserve370000/nonce1056640 unchanged. [Exact plan/current evidence](PIV1_PILOT_STATE.md), E=`/home/jerem/piv1-pilot-checkpoints/post-d109-readiness-kif-20261108-a/`.

| Evidence/status category | Existing result or remaining condition |
| --- | --- |
| Completed public Testnet | Initial staking,5SOL contribution, liquid preparation/NET settlement, integration/zero-loss restaking, genuine4of6 upgrades and D109 IdleV2 migration. Original receipts reused. |
| Authentic external programs, LOCAL | Jupiter→Manifest→Token swap, price refusal/atomic rollback and full local NET/HWM/contribution lifecycle. Synthetic local PIVgenesis/Clock/ALT; no public swap claim. Prior protected Jito/Stake evidence retains exact source/profile limits. |
| Public functional tests OPEN | First KIFclaim now prepared; claim refusal/replay/pause combinations, full delayed multi-leg/cooldown/finalization, remaining KIFcarry/governance-replacement combinations are unproved publicly. |
| Time / genuine eligibility | Next preparation waits for cadence and fresh yield/epoch/state. Current shortfall61221 is below the1.5SOL delayed-route threshold; delayed technical/rent gates were not remeasured. No fictitious yield/Clock/HWM change. |
| External infrastructure unavailable | Supported JUP6 nonexecutable/Manifestabsent; cadence cannot supply executable programs, market, route accounts or LUT. No substitute deployment. |
| Milestone reservation | Existing M4internal-callee failure remains platform-stopped/unwaived; no inspection/retry. PublicM5NOT_READY/lifecycleOPEN, no Mainnet-ready claim. |

## D109 hybrid Testnet installation and Idle V2 migration COMPLETE — 2026-11-08 UTC

Both locator pins corrected in distinct clients; one focused regressionPASS and independentGO27b6d579, approved source89505ba1/ELF882256B/047c819b unchanged, old failed evidence preserved. No new Source access/funding; original02:11:40.249–04:11:40.249UTC window used, complete03:11:27UTC/no renewal. **923Writes/10CLEAN batches/full bytes verified**, genuineSquads4of6/index6 SAMEProgram upgradeFINALIZED461913732, exact activeELF+10096zero tail/authority/capacity verified; Buffer closed/rent4482698680 returned toG0. ONE PIV1MR02 FINALIZED461913750, sameIdleV2round924B/rentdelta167640; full Config/summary/cadence/custody preserved. HWM15000045712/Jito11181318975/native21/pending0 unchanged. G04485518920; G0fees4685000/934sends937signatures consumed, missionfees**17475000**, G0feeunused15000/missionheadroom20000 do not grant extra operations. Preserve135000HOLD/370000reserve/1056640nonce and all originals. **ExecutionSTOPPED at D109 boundary.** [Exact signatures and restart checkpoint](PIV1_PILOT_STATE.md); E=`/home/jerem/piv1-pilot-checkpoints/hybrid-testnet-upgrade-20261108-a/`. Hybrid code/migration installed; authentic router/AMM execution remains LOCAL only, publicTestnet JUP6/Manifest availability still absent at latest observation. No public swap or full delayed/KIF/governance lifecycle proof, no new live trigger/Mainnet/main authority; M4OPEN_UNWAIVED/publicM5NOT_READY/lifecycleOPEN remain.

## D109 partial execution: funding FINALIZED, installation/migration STOPPED — 2026-11-08 UTC

Source→G0 **428093240** lamports FINALIZED/reconciled, fee5000; Source334997556647/G04496873960, cumulative operational funding3534482160 consumed. Mission fees now**12790000**, old135000HOLD/370000reserve/1056640nonce unchanged. Upload guard `G0_LOCATOR_PIN` refused before G0 key/native/send: an851→937 cap replacement corrupted the embedded expected SHA; actual locator hash matches retained D105 pin. **0/923 Writes**, no new Buffer/Operational topup/Squads upgrade/V2 migration. Active ELF remains800216B/85b6fd0b, candidate882256B/047c819b local only; HWM15000045712/Jito11181318975/native21/IdleV1 preserved. Failed clients/once/review/receipts remain immutable; executionSTOPPED, no automatic retry or repeated funding. Smallest next action is distinct reviewed pin-only correction, retaining original fixed02:11:40.249–04:11:40.249UTC window/caps; no restart renewal. [Canonical stopped checkpoint](PIV1_PILOT_STATE.md), E=`/home/jerem/piv1-pilot-checkpoints/hybrid-testnet-upgrade-20261108-a/`. Public router/AMM unavailable; no swap claim, M4OPEN_UNWAIVED/publicM5NOT_READY/lifecycleOPEN unchanged.

## D109 exact hybrid Testnet installation/migration approved — 2026-11-08 UTC

Explicit founder approval of proposal465b5659 at82448dc authorizes the complete finite Source→G0/Operational rent/923Writes/genuine Squads4of6 sameProgram upgrade/ONE IdleV2 migration, thenSTOP. Candidate882256B/047c819b and source89505ba1 unchanged; tests/authentic local Bank/source reviews reused, no rebuild or unchanged suite. Fresh461894924 opening confirms correct protected state, wallet balances, absent newBuffer and index6transaction/proposal. Fixed02:11:40.249–04:11:40.249UTC activation; exact adapted clients/focused execution review are the remaining pre-effect gate. Source<=428093240/fee10k, Op<=167640, G0fees<=4.7m,934G0paid sends937signatures plusSource1; old135000HOLD/370000reserve/1056640nonce retained. No live effect at this preparation checkpoint. Installation does not supply missing public Jupiter/Manifest; no swap/new lifecycle/economic/authority/Mainnet/main operation. [Canonical current progress](PIV1_PILOT_STATE.md), exact approval/evidence `/home/jerem/piv1-pilot-checkpoints/hybrid-testnet-upgrade-20261108-a/`. M4OPEN_UNWAIVED/publicM5NOT_READY/lifecycleOPEN remain.

## D108 hybrid locally validated; deployment/public swap OPEN — 2026-11-08 UTC

D108 confirms one combined500bps/ceil95% official-book loss bound; no invented1% policy. NewPIV1JS01/explicit Idle891→924B migration, separate factual swap funding/NET integration implemented; existingPIV1PS01 pause preserved. [Current design/tests/resources](PIV1_HYBRID_LIQUIDITY_DESIGN.md): targeted HOST/client and authentic local Bank PASS (1239162CU/depth4/42locks/348Bv0 with local ALT), full late rollback/price refusal/NET/HWM/full contribution; external binaries authentic, local economics/Clock/Program/SBPFv3 synthetic. Candidate882256B/047c819b, source89505ba1, independent review3b2758ec. [Exact Testnet upgrade/migration proposal](PIV1_HYBRID_TESTNET_UPGRADE_PROPOSAL.md) OPEN, no execution authority: additional operational funding428093240 plus new ceilings require separate approval. Fresh Testnet461887347 keeps Jupiter nonexecutable/Manifest absent, so public real swap remains BLOCKED. Active85b6ELF, principal/HWM and all12785000fees/135000HOLD/370000reserve/1056640nonce/consumed scopes unchanged. No chain write/signature/funding/deployment/main publication; M4OPEN_UNWAIVED/publicM5NOT_READY/lifecycleOPEN. [Restart checkpoint](PIV1_PILOT_STATE.md). Old D107 price STOP below is historical and resolved only by D108.

## D107 hybrid-liquidity Phase A; economic price gate OPEN — 2026-11-08 Europe/Warsaw

Founder changes planned shortfall liquidity:0liquid,(0,1.5SOL)Jupiter,>=1.5SOLdelayed; no new economic reserve. Dedicated codex/piv1-hybrid-liquidity from actual main86c24a1 preserves its new concept documentation and deployed85b6ELF. [Atomic staged-custody design](PIV1_HYBRID_LIQUIDITY_DESIGN.md) requires an explicit swap receipt/round format; no code/candidate/upgrade yet. STOP before Phase B on missing enforceable minimum SOL return relative to official-book Jito debit: principal+compound+positive output do not protect outgoing yield from price theft. No invented bps or caller/API authority. Current API V2build200/ExactIn/JUP6; Testnet461860990 JUP6 is a funded System account, not executable. No real Jupiter Testnet swap proven; local CPI/CU and public-chain gaps remain.9design-only selector examples/synthetic counterexample, no program tests/build/private input/signature/send/funding/newfees. Old12785000fees/135000HOLD/370000reserve/1056640nonce/consumed scopes preserved. Exact [restart](PIV1_PILOT_STATE.md); no main publication/deployment authority, M4OPEN_UNWAIVED/publicM5NOT_READY.

## D106 GitHub main publication — 2026-11-07 Europe/Warsaw

Explicit founder request authorizes one normal fast-forward of reviewed integration70aa091 plus this documentation checkpoint from main8e757252; current README entry points now match the verified deployed ELF and finalized Testnet lifecycle. No chain action, build or unchanged test rerun; historical evidence/UNKNOWN-HOLD/consumed scopes/protected Task2.3 remain. Latest chain observation and delayed-withdrawal NOT_ELIGIBLE conditions below are unchanged. D087/D101 remain active only within their exact scopes; publication is not Mainnet/economic acceptance/M4 waiver/public readiness. [Canonical checkpoint and publication receipt location](PIV1_PILOT_STATE.md).

## Delayed withdrawal readiness: NOT ELIGIBLE, no transaction — 2026-11-07 Europe/Warsaw

Bounded current finalized461707714/source461708377 observation: Jito/Clock1081 synchronized, HWM/value15000045712, principalJito11181318975/native21, genuine yield0, distribution liquid0/Idle. Earliest preparation cadence1794878819 (17November02:26:59Warsaw) is not a guaranteed withdrawal date. Current minimum1SOL delegated after0.1% protocol fee requires746165161Jito units; gross book budget1001001002. Exact current temporary Stake+metadata rent3652520 must come from OperationalSOL, whose spendable balance is0. Active canonical validator73/source verified with sufficient capacity; existing preparation/initiation/deactivation/finalization/settlement planners bind unchanged source. Wait for cadence AND genuine sufficient yield/current residual-HWM/source/rent eligibility; no ineligible preflight/send or new upgrade. Seven read-only calls, no tests/build/signing/funding/new fee.12785000confirmedfees/135000HOLD/370000reserve/1056640nonce unchanged; G0fee40000/mission45000 remain. [Exact evidence and conditions](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/full lifecycle OPEN; main unchanged.

## Strict partial principal staking FINALIZED without rounding loss — 2026-11-07 Europe/Warsaw

STOPPED/reconciled, no active writer. Distinct D101 scope from8ae93b6 uses unchanged active ELF85b6fd0b and strict economic rules. Fresh current Jito accounting confirms maximum valid amount**4999811286lamports**, minted**3726954301Jito units**, liquid residual**21**; all21 larger amounts fail strict preservation. Five focused HOST checks and independent source/scope review PASS; one ordinary exact-message unsigned standard preflight PASS, then one signature/send. **FINALIZED461705271**, signature**3XGQBc4waJHGeyFdBRDjbVEZgXmXdNUMKtWMiyeLHJCjYn2DY3kWieM1c4ZT9gksVoCUG3aEhWd4neV5chL8jNxx**,930851CU/fee5000. Actual historical value**15000045712→15000045712**, HWM unchanged, principalJito**11181318975**, pending/escrow0/Idle; custody/cash/exact receipt reconciled. No program/deployment/policy/funding change, old refused original/HOLDs preserved. Confirmed fees**12785000**, remainingmission45000/G0envelope40000;135000held/370000reserve/1056640nonce unchanged. Scope consumed; next is a separately bounded eligible remaining lifecycle test, respecting next distribution cadence1794878819. [Canonical restart/evidence](PIV1_PILOT_STATE.md). Main unchanged; M4OPEN_UNWAIVED/publicM5NOT_READY, full lifecycle still OPEN.

## D105 exact upgrade and5SOL integration FINALIZED; staking6033 safely refused — 2026-11-07 Europe/Warsaw

STOPPED/no active writer. Source20216520FINALIZED/fee5000/cumulative3106388920; approved new Buffer838/838Writes/800216B exactSHA85b6fd0be8265d159c78b6cd1195a89c06d592856c8885547c24306233a98584 complete. Same-Program genuineSquads4of6/index5 upgradeFINALIZED461537470/4mjVCTqR…; exactPD+92136zeros/unchangedauthority/economics, Buffer rent4065935480 returned and newSquads6502400locked. One original70receipt-read HOLD independently reconciled exactFINALIZED before distinct reviewed continuation; failedrun/original preserved, never replayed. Old tests/source evidence reused; no suite/build/qualification repetition.

Actual `PIV1IP01` **FINALIZED461537590**, signature31i7pkFXC67RVSr5vgzcbNZdt99eG3vw9NujuBW1NgeZpNb6AYw4RS4beqpKjjHejRu6snpR1ZMqTPsPqTDwNAEm/fee5000/**594108CU**:4999811306pending+1escrow→principal4999811307, full5SOL contribution→HWM**15000045712once**, Jito7454364674unchanged/pending0/escrow0/Idle. D105 consumes848G0sends/851native-Ed; no repeated historical distribution/deposit/stake.

Separate ordinary D101 full-queue staking original3ncj8PXQ… explicitly refused in preflight **6033 PrincipalDepositHistoricalValueLoss**,85436CU/noCPI; quote projects1lamport floor loss. No initial exception extension/economic change. Original expired, NULLstatus/explicitNULLreceipt/all16economics+G0 unchanged jointly reconcile fee0/noeffect; oldfailedrun/HOLD stays preserved, never resend. Total confirmedfees**12780000**, old135000HOLD/370000reserve/1056640nonce unchanged, missionremaining50000/G04068785720. Smallest next task: bounded fresh strict-conservation-compatible amount analysis, then distinct D101 scope; no new program change/upgrade. Exact [receipts/restart](PIV1_PILOT_STATE.md). Main unchanged/M4OPEN_UNWAIVED/publicM5NOT_READY; real integration works, full lifecycle still incomplete.

## D105 founder approval; funding finalized and new upload ACTIVE — 2026-11-07 Europe/Warsaw

D105 explicitly approves exactproposal49dbc803/source83eae566/800216Bcandidate85b6fd0b and new funding/resources, preserving consumed D102/D103/D104. Single continuation uploadwriter434371 active; never restart from this dated offset without later receipt reconciliation. Source20216520 FINALIZED461528119/1ax9FV9m…/fee5000, cumulative3106388920; G0 funded4079543120, known Sourcefloor intact. New Buffer2UcoRX… createdFINALIZED461528352/rent4065935480/LoaderG0.Initial accepted write70 independently reconciledFINALIZED/exactreceipt/fee5000/full71prefix; failedrun/HOLD retained, never replayed. Distinct reviewed upload-b continuation from67876 uses only bounded3NULL-receipt READ retries. Last fullCLEAN271/838,567remaining/259076offset; execution continues. Actual G0fees1360000/native-send272 at CLEAN; missionconfirmed9885000 then, cap12830000/newG0cap4300000. Fixed expiry05:54:48UTC/06:54:48Warsaw; no renewal. Prior tests/runtime/source review reused, one focused execution adaptation reviewPASS, no build/suite/qualification repeat. Governance/integration and separate strict D101stake source reviewsPASS; none invoked, runtime/fullbyte/actualprior-finality gates remain.135000HOLD/370000reserve/1056640nonce/HWM10000045712/pending5SOL/Jito7454364674/Settled preserved. Exact [restart/evidence](PIV1_PILOT_STATE.md); main unchanged/publicM5NOT_READY/M4OPEN_UNWAIVED.

## Pending-integration CU correction: local PASS, next upgrade OPEN — 2026-11-07 Europe/Warsaw

NO LIVE EXECUTION. Exact pending integration source83eae566 adapts settlement's runtime-readonly hash reuse only; all initial/current/writable/host/CPI/economic checks retained.12focused host tests PASS, stripped800216Bcandidate85b6fd0b built without stack errors. New captured Settled-state Bank case PASS**594108/1400000CU**,57.6% headroom:4999811306pending+1escrow→principal, full5SOL→HWM15000045712once, Jito7454364674unchanged/Idle; wrongcustody6017/replay6034/late-outer Bank rollback pass. Same-candidate necessary settlement regression PASS694052CU. Local synthetic loaders/payer/captured Clock/rentEpoch normalization limits explicit; initial compile/absent-PDA fixture failures retained, no program/ELF rebuild after fixture correction. Focused independent review/evidence at [canonical checkpoint](PIV1_PILOT_STATE.md).

[OPEN exact Testnet upgrade proposal](PIV1_PENDING_INTEGRATION_COMPUTE_UPGRADE_PROPOSAL.md): SAMEProgram/Vault0, candidate fits892352capacity, distinct Buffer2UcoRX…/838Writes/currentindex4→new5. Public quote461516739: G04059326600, Buffer4065935480+Squads6502400+fees4300000+floor2805240→newshortfall20216520. Requests ONE new Source transfer/fee<=10000, newcumulativefunding3106388920 and missionfee ceiling12830000; none approved or spent. D102/D103/D104 consumed. Current activeELF9e07/roundSettled/HWM10000045712/pending5SOL/escrow1 unchanged; integration and furtherstaking NOT live-finalized.8520000confirmedfees/135000held/370000reserve/1056640nonce unchanged. STOP for exact new founder upgrade/funding approval, no routine old-scope renewal. Main unchanged/M4OPEN_UNWAIVED/publicM5NOT_READY.

## D102 upgrade and first NET settlement FINALIZED; pending integration blocked by actual CU failure — 2026-11-07 UTC

STOPPED/no active chain writer. D103+D104 external Source funding3086172400/fees10000 FINALIZED, both rights consumed; Source329332063807→326245881407, G0 funded4070074000. Exact approved798352-byte9e07ELF upload **836/836 COMPLETE**, all837 originals/receipts/full bytes checked. SAMEProgram/Squads4of6 upgrade FINALIZED461510564/signaturejDKioGsNbyzSvzrL5tv9Bfm1FfA76DZjSbokSmZTXSnDfcNmMKSz4DLbYBKKHzuHcKa1Pet2amyTK3zfx2C4rWD; exact ProgramData bytes+94000zeros/unchangedauthority/economics, Buffer closed/rent returned, Squads index4/four actual votes. ONE fresh settlement FINALIZED461510640/signature26yJKYcRR3161TjffhAtyCgagPkFkMyZm2auZaSbRhNPkmDXaYUrtpT2o3VQV9iuhuBvv8e8skv3aomZ9MAT74Bk: NET138297HTFP/45708team/4688KIF, escrowdust1, HWM10000045712, pending5SOL, roundSettled. D101 ordinary practical workflow; prior targeted source/runtime/review evidence reused, no unchanged tests/qualification/upload repetition.

Dependent integration original3KLbBDt3pfcS5oaeiV2RyARzKY9nwv1THMMHAsD3ia24P3uuXkvzDBdgJYG39wdsjR6szfPmq92N3PriL2ea4iNN explicitly refused in preflight **Computational budget exceeded**,1399494/1399550CU after two simulated System CPIs. No acknowledgement/retry. Expired original/NULL status/explicit NULL receipt/full unchanged economic and G0 state jointly reconcile no effect/fee0; missing result in first batch is preserved, never equated to NULL. Integration/further staking BLOCKED. Actual D102fees4245000/native850/sends847; total confirmed8520000, old135000HOLD/370000reserve/1056640nonce rent unchanged, G04059326600. Smallest next task is focused integration CU correction/evidence; another ELF deployment is outside consumed exact D102 upgrade and requires its own explicit resource/deployment scope. Exact originals/results/source pins and restart at [canonical checkpoint](PIV1_PILOT_STATE.md). No Mainnet/main publication/cleanup/new Program or economic change. M4OPEN_UNWAIVED/publicM5NOT_READY; complete lifecycle remains open.

## D104 funding complete; D102 upload ACTIVE/CLEAN505 — 2026-11-07 Europe/Warsaw

D103+D104 Source→G0 cumulative3086172400/unchanged3.1SOLcap, two explicitly authorized finalized originals/fees10000; Source329332063807→326245881407 and fundedG04070074000. Buffer created/rent4056466360/LoaderG0, exact9e07ELF upload in progress. Last fullCLEAN505/836, remaining331, nextOffset482780, fees2530000/native-send506. ONE active upload-b writer has continued; check actual process/every later original before restart. Initial accepted write4 now public FINALIZED/exactreceipt/readback, never replayed; its initial read error unavailable. New bounded readonly-only retries record actualHTTP_RATE_LIMIT without resend. No upgrade/settlement/integration/furtherstake yet, no test/build/history repetition.135000oldHOLD/370000reserve/1056640nonce/HWM10SOL/pending5SOL/escrow preserved. Exact [restart/evidence](PIV1_PILOT_STATE.md). Main unchanged/publicM5NOTREADY/M4OPEN_UNWAIVED.


## D103 Source transfer FINALIZED; STOP before Buffer on omitted Squads rent — 2026-11-07 Europe/Warsaw

Source329332063807→326252388807/G0983901600→4063571600; ONE external operational transfer3079670000 FINALIZED461499959/signature2KJeRL88hqtZCAVimJ2z94AbKMkkGMQS6CTEWWi5ms1e8AcAcd5fEQKeHP51Myw2QDF4SxNtXMRkHqbddtvsmb2e/fee5000, exact receipt/balances reconciled. KnownSourcefloor259000005000/oldholds preserved, existing source secure-reader/native infrastructure only, no new/copied keys. No new faucet credit. Original/sourcefund1native/1Ed/1send consumed. Actual whole upgrade quote reveals omitted Squads rents2570480+3931920=6502400; requiredG04070074000 versus actual4063571600. STOPPED before Buffer creation, no upload/governance/settlement/integration/further staking; source94e3/ELF9e07/tests694052CU/reviews reused, no build/test/qualification. ONE [OPEN count amendment](PIV1_D103_FUNDING_COUNT_AMENDMENT_PROPOSAL.md) asks one additional Source transfer of current6502400shortfall within remaining20330000 of existing3.1SOLcap, fee<=10000; explicit approval needed because D103 authorized only one Source send. Total confirmedfees4270000 includes separately accounted5000Sourcefee; D1024.3mfees/860sends/864native-Ed unused,10mmission ceiling.135000HOLD/370000reserve/1056640nonce/HWM10SOL/pending5SOL/escrow188694/evidence intact. Exact [restart/evidence](PIV1_PILOT_STATE.md); main unchanged/M4OPEN_UNWAIVED/publicM5NOT_READY.


## D102 settlement-fix upgrade approved; STOP on free-faucet funding — 2026-11-07 Europe/Warsaw

Verified baseline05d5c03; containing commit records D102 exact new founder approval, preserving D101 and all historical scopes. Source94e3/798352-byte candidate9e07 and existing tests/SBF694052CU/reviews reused; no rebuild/qualification. Fresh finalized opening verifies same Testnet Program/active ELFbeb0/unchanged SquadsVault0 authority, approved newBuffer ABSENT and EscrowFunded/HWM10SOL/pending5SOL preserved. ONE requestAirdrop(3.1SOL,G0) returned HTTP410/RPC410, faucet closed; official web interface excludes agent requests, no automated submission. Another documented public faucet GET returned429, no funding request. New funding0, G0cash983901600 versus quoted Buffer rent4056466360; required additional3079670000 including current caps/floor, free cap3100000000 unused. STOPPED, no private access/sign/send/newBuffer/upload/upgrade/settlement/integration/staking or newfees/rent. This is funding insufficiency, not a new program defect or permission request.4265000fees/135000oldHOLD/370000reserve/1056640nonce preserved; D1024.3mfees/860sends/864native-Ed unused, missionceiling10m. Exact directive/receipt/opening/error/results at `/home/jerem/piv1-pilot-checkpoints/m5-practical-functional-tests-20261107-a/D102-upgrade`; [canonical restart](PIV1_PILOT_STATE.md). Next free Testnet faucet credit to SAME G0 within3.1SOL, verify credit/sufficiency, then authorized upgrade/functional continuation without routine reapproval. M4OPEN_UNWAIVED/publicM5NOT_READY/main unchanged.


## D101 first liquid preparation FINALIZED; actual settlement CU defect corrected locally — 2026-11-07 UTC

STOPPED/no live writer. Source/publication baselineff5385f; containing commit publishes result. D101 practical workflow used ordinary recent-hash/G0/one-send/standard-preflight without old repeated historical qualification. PIV1PD01 signature2UFb6LQwqYnnUXRFsePYN15275ZYQeSTWJjTMPb49BTiEbbTwvMPdRzUHGj1XYWyboYqDRJpkEkSt6DaudG7Cv5z FINALIZED461486432/fee5000/CU965854: gross234405, exact188694pending→escrow; frozen138298HTFP/45708team/4688KIF/45708compound/3dust, no actual beneficiary payment yet. HWM10SOL/pending5SOL preserved; prepared1794014819/next1794878819. Dependent PIV1SD01 explicitly refused in preflight (`Computational budget exceeded`), no broadcast acknowledgement/settlement effect/extra fee. Old signed original expired and is never replayed; explicit error plus reconciled state/payer/expiry, not NULLreceipt alone, establishes rejection.

Minimal source correction reuses runtime-immutable readonly data hashes after fixed System CPIs, preserving initial hashes/current metadata/writable hashes/custody. Three host tests/source review/SBF build PASS. ONE captured-state SBF test PASS694052CU/1400000: net payouts138297/45708/4688, extra netdust1, HWM10000045712, pending5SOL preserved. Failed first gross-versus-net test assertion retained and corrected without economics changes. Candidate798352B/SHA9e07c307 is NOT deployed; old approvedProgram/authorities remain active. Integration/further staking NOT ATTEMPTED.4265000fees/135000oldHOLD/370000reserve/1056640noncerent/1640000unallocated preserved. All evidence at `/home/jerem/piv1-pilot-checkpoints/m5-practical-functional-tests-20261107-a`.

Next is the [OPEN exact upgrade/resource proposal](PIV1_D101_SETTLEMENT_COMPUTE_UPGRADE_PROPOSAL.md), requiring explicit new deployment/funding/fee-cap approval under D101 before any new Buffer/upload/governance effect. No new decision is implied. After validated governed same-Program upgrade, one fresh settlement with accepted NET-floor reconciliation, then dependent pending integration. Exact restart/evidence at [pilot checkpoint](PIV1_PILOT_STATE.md). Public M5 NOT_READY/M4OPEN_UNWAIVED/main unchanged.


## D101 practical Testnet functional workflow approved — 2026-11-07 Europe/Warsaw

New explicit founder authority supersedes conflicting excessive off-chain gates for NEW functional scopes; prior D100 qualifications/HOLD/evidence remain consumed unchanged. Use existing Program/accounts/G0/dependencies, ordinary fresh recent blockhash/immediate signing/standard preflight/one send/finalized actual-state reconciliation. No unrelated public balance/APR/history blocker or repeated full qualification/independent approval. Preserve economic custody/HWM, exact destinations, finite fees/funds/private-key protection and original-only uncertainty handling. Initial existing10SOLHWM/5SOLpending/4260000fees/135000held/370000reserve/1056640nonce rent unchanged. No new transaction yet; preparation→settlement→integration→staking depend on actual success. No Mainnet/deployment/authority changes; public readiness remains NOT_READY. Full D101 differences and restart at [pilot checkpoint](PIV1_PILOT_STATE.md).

## D100 APR correction PASS; complete qualification C FAIL on protected Token-program balance — 2026-11-07 Europe/Warsaw

STOPPED/no live scope. Baseline633ffc0/containing commit publishes integration only. Exact APR readera9deaa11 validates source-defined rollover before NEW opening only; productioncore2b0 and all bound-original/admission methods unchanged. One real-response focused regression8categories/13outcomes PASS/review53ede6ce; old9+2 tests reused. ONE caps0 C scope921735ff/fixed300s consumed: current full37 finalized461478541/Clock1794013107, Solana/Jito epochs1081, supply3316739340990/currentgross234405/HWM10SOL/pending5SOL/protected16 unchanged. APR rollover PASSED; full protected comparison refused Tokenkeg executable account balance11141440→11142440(+1000), owner/executable/data unchanged but attributionUNKNOWN. No assumption about harmless donation or underlying ProgramData; no guard relaxation. Qualification FAIL before simulation/BIND/sign/send; complete timings NOTMEASURED, normalexit1/5.218657s/no orphan. Actual preparationBLOCKED/allocations0/timestamp-nextten-dayUNKNOWN; nonceFFAK/full8e3e unchanged. Newfees/reservations0;4260000fees/135000held/370000reserve/1056640nonce rent/1645000unallocated/alloldoriginals preserved. Next ONLY bounded disposition of exact Token-program balance change before any distinct future scope, no retry/newqual now. D087/D100 unchanged; no settlement/integration/staking/Mainnet/main publication. Exact source/evidence/restart at [pilot checkpoint](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY.

## D100 epochs synchronized; opening reader blocks before any qualification — 2026-11-07 Europe/Warsaw

STOPPED, no live scope. Baselinee3f1345/containing commit publishes integration only. ONE public batch/full37 finalized slot461474165: Clock and pool epoch1081, supply3316739340990 matches mint, pooltotal4449496680246; protected16/HWM10SOL/pending5SOL/nonceFFAK unchanged. Genuine observed yield234405, conservative historicalvalue10000234405; no actual allocation/preparation/timestamp/ten-day boundary. Existing new-opening guard rejects two updated upstream APR fields at419/427 (`FRESH_POOL_ONLY_TOTAL_SUPPLY_EPOCH_FIELDS`); all other pool bytes outside current totals/epoch AND these two APR counters unchanged. Complete D100 qualification NOT ATTEMPTED, no simulation/sign/send/newfees/reservation. All previous source/HOST reviews reused, no tests/code changes.4260000fees/135000held/370000reserve/1056640nonce rent unchanged. Next smallest correction is exact source-bound APR reader compatibility plus actual-response regression/review, then a DISTINCT complete qualification under D087/D100. No bypass/retry/oldscope renewal/downstream execution/Mainnet/main publication. Exact evidence/restart at [pilot checkpoint](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY.

## D100 source/HOST review PASS; real qualification FAIL on current Jito epoch — 2026-11-07 Europe/Warsaw

STOPPED; no live scope/signature/send. Source baseline `1398ef2d`; containing commit publishes integration only. D100 dedicated client `2b0c27bb`/effects `d0b194e4`/SDK `0be277ce`, nine focused HOST categories plus two targeted additions PASS; independent source and final prepared-scope reviews PASS. ONE actual caps0 qualification consumed: finalized slot 461469514, Clock epoch1081 versus Jito pool lastUpdateEpoch1080; supply matches 3316738623763. `CURRENT_OFFICIAL_POOL_SUPPLY_EPOCH` refused before simulation/original BIND/native/send; complete timing/lifetime NOT MEASURED. Normal exit1/6.812543s/no orphan. Protected16/10SOL HWM/pending5SOL and existing G0 nonce FFAK/full8e3e unchanged. Preparation BLOCKED; actual allocations0/timestamp and next ten-day boundary UNKNOWN; 182505 gross is historical, current eligible yield UNKNOWN. No new fees/reservations; cumulative4260000/135000held/370000separate reserve/1056640nonce rent/1645000unallocated unchanged. All originals/HOLDs/evidence preserved. Next only official-pool epoch observation and independent disposition of consumed qualification before any distinct complete qualification; no retry or downstream execution now. Existing upload/upgrade/stake/Deposit not repeated; D087/D100 remain bounded. Exact evidence, code and restart at [pilot checkpoint](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY; no Mainnet/main publication.

## D100 founder nonce-preparation approval confirmed; runtime gates OPEN — 2026-11-07 Europe/Warsaw

Exactproposal4ae070fd/directivef4cc65fb/approvaldb4b6afc recordedD100 after no-conflictcheck. ONLY one intended initialPIV1PD01, existingG0nonceFFAK freshlyverified/noadoption; explicit signedpacket long-lived/lateeconomicintent risk accepted, no on-chain amount-sequence-expiry guarantee. Current37/full7simulatedpoststates/CPIindex4/native nonce lifetime replace recent40 only here;1s/.9/20/fullcurrent-source-history-WAL-financial-HOLD unchanged. Minimal implementation/focusedchangedtests/independentreview/ONEcompletecaps0qualification remain OPEN; only actualPASS+separateexactliveGO allows1native/1Ed/1send/fee<=10000/rent-funding0/300s, thenSTOP. No new effect, nonceadvance, program/economicrulechange or lifecyclecontinuation.836Writes/upgrade/stake/5SOLDeposit finalized, not repeated; preparationBLOCKED/allocations0/settlement-integrationNOTSTARTED/nextten-dayUNKNOWN.4260000fees/135000held/370000reserve/1056640nonce/1645000unallocated/10SOLHWM/alloldoriginalsHOLDs preserved. Exact restart at [pilot checkpoint](PIV1_PILOT_STATE.md); [D100](PIV1_DECISIONS.md#d-100--confirmed--provisional-one-initial-testnet-liquid-preparation-using-the-existing-native-nonce). No Mainnet/cleanup/main publication; M4OPEN_UNWAIVED/publicM5NOT_READY.

## Initial liquid nonce feasibility PASS; D100 proposal INACTIVE — 2026-11-07 Europe/Warsaw

STOPPED at founder security approval; sourcebaseline1bc37ff/containing commit publishes integration only. Actual pinned production builder nonce projection fits legacy1101message/1166wire/1232limit/66spare/31keys/oneG0signature; AdvanceFIRST/THREEunchangedComputeBudget/PIV1PD01index4. Corrected offline-v2 networkdenied normal0, no runtime qualification; original payer-global-metadata assertion refusal preserved. ONE read-only prerequisite nativeTLSbatch/fivemethods/context461457613 confirms existingG0nonceFFAK/full8e3ee7d9/System80/rent1056640/10knownfinalizedhistory, currentG0983906600/fee5000/full848Jitolist and35nonClockrows unchanged. No global competing-packet absence guarantee or nonce reservation. Currentrealgross182505/HWM10SOL/Jito7454364674/pending5SOL/Idle/sequence0; actualallocations0/preparationBLOCKED/settlement-integrationNOTSTARTED/nextten-dayUNKNOWN.836Writes/SAMEProgramupgrade/stake/Deposit not repeated.

[ONE D100 proposal](PIV1_D100_ONE_LIQUID_PREPARATION_DURABLE_NONCE_PROPOSAL.md), SHA256 `4ae070fd62a42ad6e0d1904e7904d61b3ea6ca6e67194e9c2294c3213143dd6b`, is OPEN/INACTIVE: one intended initial preparation only, no settlement/integration/nonce inheritance. Future full7observedpoststates via2x5/samebank/replaceFALSE avoid inference; current37 includes bounded nativeRecentbody predicates. Existing1s/.9/20/source/history/custody/WAL remain; replacing40height lifetime needs explicit D100 approval. Amountless/sequence-less/expiry-lessPIV1PD01 can execute late against changed economic state; admission5SOL/initialoutputs are not hard on-chain caps. Specific founder acceptance is required; exact intent enforcement would need an on-chain prerequisite, not a client timer. No implementation/program change/new simulation/qualification/native/sign/send/fee/reservation/funding/cleanup/Mainnet.4260000fees/135000held/370000reserve/1056640nonce/1645000unallocated unchanged; oldA5000/finalityUNKNOWN/SIGKILL and alloldHOLDs preserved. Next approval→minimal reviewed change/focused tests→ONE complete qualification→separateexactliveGO only. Exact evidence/restart at [pilot checkpoint](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY; lifecycle incomplete/main unchanged.

## Fresh first-liquid state PASS; recent-hash lifetime qualification FAIL — 2026-11-06 UTC

STOPPED/no runtime; sourcebaselineb56580b/containing commit publishes integration only. Existing836Writes/SAMEProgram upgrade/10SOL stake/5SOL Deposit remain finalized, not repeated. Static/history preparation precedes fresh coherent36-account opening461447426/epoch1080; entire current848-record Jito list and pool/reserve/mint provenance PASS. ONE same-bank exact unsigned two-simulation/full6economic-payer poststate observation PASS965827CU; ALL35nonClock rows remain exact at both admissions. Current realgross182505/value10000182505/HWM10SOL/Jito7454364674/pending5SOL/Idle/actualallocations0. No structural shared-Jito failure or new equality exception. PreparationBLOCKED; settlement/integrationNOTSTARTED, next ten-day boundaryUNKNOWN.

ONE actual complete caps0C qualification FAIL: beforeSignCOMPLETE0.4735493455s PASS/120heights/validTRUE;20.0001482489s reserved native deadline without native/VERIFY/signature; beforeSendH412821263/LVH412821258/validFALSE, expired5/45short of40. Receive-age completion not reached; actual native/VERIFY durations UNKNOWN. Root normal1/52.390130916s/no signal/orphan/resource failure. B pre-RPC import failure and distinct narrow C correction preserved; no consumed scope renewed. Independent actual review96d8dd6c verifies36files/25anchors/5WAL, current/fullheld/source/raw state. Focused changed-path evidence reused, no unchanged suite/build/upload/upgrade/stake repeat. No live scope/private key access/sign/send/fee/new financial reservation. Full current/source/Node/history/WAL/1s/40/20 controls unchanged; no nonce-policy inheritance. Existing realA unsigned/no recorded send is NOT fee/finality clearance: old hash expiry confirmed,5000HOLD and ownerSIGKILL/normal-exit uncertainty retained.

4260000confirmedfees/135000held/370000separate reserve/1056640lockednonce/1645000unallocated missionfee pool unchanged; all old originals and consumed scopes preserved. Next only a bounded review of measured whole-original lifetime headroom before another qualification, no blind retry or new security exception. [ONE standalone sanitized diagnostic](PIV1_FIRST_LIQUID_FRESH_QUALIFICATION_20261106.md), SHA256 `487dea3cbab9001affdcf4cba69b9171cf5ae61440f36634a2eed089418f1d10`; exact paths/restart at [pilot checkpoint](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY; lifecycle incomplete/no Mainnet/main publication.

## First liquid lifecycle STOP before signer on shared Jito-state change — 2026-11-06 UTC

STOPPED/no runtime. Sourcebaseline5da08d3/containing commit publishes integration only. Existing836Writes/SAMEProgram upgrade/10SOLstake/5SOLDeposit finalized, not repeated. New dedicated ordinary-D087 clientd63d6944/owner12639258,7+7focusedHOST and ONE coherent two-simulation/full6mutablefee-row observation PASS; all actual1s/40/full36/sourceNode/history/WAL/original/security gates retained, no policy exception. Consumed exactscopea61ed996/GObfcb2971/fixed1794004171–4471 STOP before_sign: shared Jito reserve cash−1001666240 and validator list847→848, full protected PIV1/pooltotal/mint/beneficiary/G0/nonce unchanged.123heights/validTRUE/fee5000; complete receive-age gate not reached, no lifetime failure established. native0/reserved1/send0, durableHOLD792e0243; parentexit1/workerSIGKILL afterHOLD/no survivor; no normalworkerexit proof/retry.

Fresh461437891/epoch1080: realgross182505/HWM10SOL/Jito7454364674/pending5SOL/Idle/lastsuccessfulNone/KIFliability0. PreparationBLOCKED, settlement/integrationNOTSTARTED, actualallocations0; next ten-day timestampUNKNOWN.4260000confirmedfees unchanged; old130000held+new5000reservation=135000held/370000separate reserve/1056640nonce rent/1645000unallocated missionfee pool; currentoriginalfee/finalityUNKNOWN and everyoldscope/HOLD preserved. Full106closure+432held audits unchanged; boundedresource expansion only. Next exacttask: retained-failure disposition and ONE late fresh coherent opening/new preparation scope, without weakening full shared-account equality or replaying originals. [Standalone sanitized diagnosis](PIV1_FIRST_LIQUID_LIFECYCLE_20261106.md) and [restart checkpoint](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY; functional lifecycle incomplete/no Mainnet/main publication.


## Real yield / ONE canonical 5 SOL contribution FINALIZED; lifecycle OPEN — 2026-11-06 UTC

STOPPED/normal0/no writer. Source baseline156ef06/containing commit publishes on integration only. Existing836Writes/SAMEProgram/approved798544ELF/initial10SOL stake remain finalized, not repeated. Fresh epoch1080 (stake1077),7454364674principalJito units conservatively10000182505lamports/HWM10SOL: real gross182505, initial1lamport deficit recovered. D087 explicit5SOL Deposit finalized461423485/readback461423493, exact original2TVjq...fefSS/5000fee/rent0/oneG0signature+send; full34post/CPI/event/WAL/once/432held+60closure reviewed. Pending recognized5SOL/physical5000650240, HWM10SOL/Jito unchanged; G0cash983906600 from reviewed external operating funds, Source untouched. Independent actual review26931544 at [pilot checkpoint](PIV1_PILOT_STATE.md); seven changed HOST categories/ONE exact Deposit simulation reused, no suite/upload/upgrade/stake repetition. Ordinary finalized recent hash/1s/40heights retained (125/81heights observed); no D099/governance exception inherited. A zero-original activation stop preserved, distinct B consumed/no replay.4260000fees/130000held+370000reserve/1650000remainingfee pool/1056640nonce rent; no new financialUNKNOWN.

ONE noncommitting functional batch confirms pending idempotence, liquid preparation146915frompending/182505realgross, and6034/6000 rejections. Simulated fee-payer poststate unobserved, no complete live qualification/exception; actual roundIdle/lastsuccessfulNone/KIFperiod0bitmap1/liabilities0 remain. No ten-day timer from stake/deposit; next separate reviewed liquid preparation→settlement→pending integration needs fresh payer/recipient/rent/pool/Clock/KIF/custody/lifetime checks. No real distribution/integration/restaking yet. Storage read-only:10.75GiBavailable,≈2.17GiB intermediate candidates/22.32GiB archive candidates; external verified recovery OPEN, zero destructive cleanup. [Accounting, bounded next plan and exact storage paths](PIV1_YIELD_CONTRIBUTION_STORAGE_20261106.md). Complete lifecycle/M4/public readiness still OPEN_UNWAIVED/NOT_READY; no Mainnet/main publication.

## D099 first real JitoSOL stake FINALIZED; lifecycle remains OPEN — 2026-11-03 UTC

Execution STOPPED/normal0/no survivor. Existing836Writes/SAMEProgram upgrade/798544ELF remain finalized. ONE separately reviewed D099 original finalized460130600:10SOL→7.454364674JitoSOL,5000actualfee/rent0/1native1Ed1send; full actual34/receipt/nonce successor retained. Principal/HWM10SOL, conservative value9999999999lamports;1lamport quantization cost PROVISIONAL/TESTNET ONLY/no fictitious yield. Eleven focused HOST categories +static/input gates PASS; ONE complete caps0qualification PASS(.456693/.405495s,1s/.9target/native20 preserved). Live resulteb3efdbe/root4341e55e/33.739766s; independent terminal review 95480e86 (GO; exact original/finality/poststate/nonce/WAL/once/normal waits).4255000fees/130000held+370000reserve/1655000remainingfee pool/1056640lockednonce; all oldHOLDs/consumed scopes intact. D087 continues; D099 ONE stake and qualification consumed, no nonce/audit/timing inheritance. Next read-only conservative-value/yield reconciliation, then separately reviewed functional scope. Lifecycle/withdrawal/settlement/compounding/KIF NOT yet complete. Exact receipts/source pins/restart at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY; no Mainnet/main publication.


## D099 approved one-stake nonce policy; execution INACTIVE — 2026-11-03 Europe/Warsaw

Exact founderapprovalc505 recordedD099/directdirective+receipt at [pilot state](PIV1_PILOT_STATE.md); no newerconflict/no scope activation. Minimalnonce derivative/targetedtests/static/review thenONEcaps0completequalification mandatory beforedistinctliveGO/ONEinitial10SOLstake. Preserve1s/.9/native20/current34/fullsourceNodehistoryWAL/econHWM10SOL; explicitAdvancefirst/nonce-lifetimepredicates/newnonceSIMpoststateinference approved, noD093–D097audittiminginheritance. Longlived signedwire/failednoncefee/10SOLexposureUNKNOWN-HOLD guards retained; no extraadvance/replacement. Existing836Writes/nonce/8Squads/SAMEProgram/798544ELF FINALIZED; stakingNOTSTARTED.4250000fees/130000held/370000reserve/1056640nonce rent unchanged. No sign/send/funding/newaccount/Mainnet/mainpublication. Sourcebaseline4664ab1; containingcommitpublishespolicyonly; M4OPEN_UNWAIVED/publicM5NOT_READY.

## Staking lifetime: conventional budget NOT DEMONSTRATED; one-nonce decision OPEN — 2026-11-03 Europe/Warsaw

STOPPED/no runtime. Source baselined9eb047/containingcommitpublishes.836Writes/nonce/8of8Squads/SAMEProgram/798544ELF remain FINALIZED, stakingNOTSTARTED. PathA NOT_DEMONSTRATED (not impossible): Cnative20/VERIFY11 reservations were not actual performance; no fresh conventional qualification/shortening/optimization. ONE actual offline SDKprojection/networkDENIED PASS878message943wire24keys1G0/exactold3IX+Advance; host.158532224s proves structure only. ONEsameprovider5method publicread/noeffects/qualification: context460096322/currentnonceSystem80/G0/value3bQ/datae9a/rent1056640 matchesfinal846; quote5000/G0cash5983916600,9visiblefinalizedknownhistory. No globalabsence/runtimeGO implied. PathBstructuralYES; newfoundersecuritydecisionREQUIRED. ONE sanitized [proposal](PIV1_D098_ONE_STAKE_DURABLE_NONCE_PROPOSAL.md) SHA c50559a09e5a68b6a9cc19a502cd098aa3699834c56266e33ea3c82a280a67f2 explicitly bounds one10SOLnonce stake/lifetimepredicate replacement/newnonceSIMpoststateinference/longlivedsignature/failurefee+nonce/HOLD; no governanceaudit/timinginheritance,1s/.9/20 preserved. No nonce implementation/livequal/sign/send/newaccount/funding. D087/D098 unchanged/notnonceauthority; next exactproposalapproval thenminimalchangedpath/qualification/reviewgates.10SOLHWM/4250000fees/130000held/370000reserve/1660000fee pool/1056640nonce rent/alloldoriginals preserved. Evidence/projection/currentread hashes at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## D098-C semantic CPI reader PASS; real qualification STOP on original expiry — 2026-11-03 Europe/Warsaw

STOPPED/no active execution. Source baseline664ef5a; containing commit publishes. New dedicated core77fe0a84 corrects only CPI representations; all actual economic/source/admission/sign/send/closure methods unchanged. ONE genuine retained-response regression PASS7categories/normal0, actual static completeness PASS169pins/432held/oraclea1c bothmaps, installed authorized-prefix PASS; reviewsbd46ef95/5759cdc5. Canonical parsed meaning is verified, not the omitted original raw preimage; no security-policy relaxation. ONE distinct C caps0 scope18700c54, fixed1793709208–1793709508 consumed/no renewal, genuine fresh simulation PASS and complete before-sign0.288500871s PASS. Before-send validFALSE/height411476062 exceeds LVH411476027 by35,75short40; fee5000/genesis correct. Native20s and chosen VERIFY11s are reservations only; no actual native/VERIFY/sign/send/fee/rent/new financialHOLD. Final1s/.9s/Hfinal/whole-original budget NOT QUALIFIED. Failure9352c9f6/terminal32a0a2c8 normal1/54.679916120s, no resource/signal/orphan; failed postReceive35.795s is OLD sign sample age, not send age. Independent actual reviewc6233012 verifies fresh simulation/unsigned original/protected rows and STOP; no successful full terminal closure claimed. Existing836Writes/nonce/8of8Squads/SAMEProgram/approved798544ELF remain finalized; stakingNOTSTARTED. Protected principal/HWM10SOL/G0cash5983916600;4250000fees/130000held/370000reserve/1660000fee pool/1056640nonce rent preserved. ONE sanitized standalone diagnostic and exact new source/evidence paths at [pilot state](PIV1_PILOT_STATE.md). Next only a credible whole-original budget from retained evidence; no new runtime/optimization/security relaxation/nonce inheritance. D087/D098 unchanged, all consumed scopes/HOLD preserved; M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## D098-B static dependency PASS; real simulation CPI-format STOP — 2026-11-03 Europe/Warsaw

STOPPED/no active writer. Sourcebaselinea54dd4e/containingcommitpublishes. Existing836Writes/nonce/8of8Squads/SAMEProgram upgrade/exact798544ELF remain FINALIZED; actualstakingNOTSTARTED. Correcta1c17f54oracle pin added to NEW inert91eeabc0, originaloracle/core/economic rules unchanged. ONEactual-source-audit focusedchecker53c93fa1 rejects missingoracle/accepts fullcorrected166current+432held/14closure graph, result5c1ab7c3/normal0; installed actualauthorized-prefix PASS/3cb97fe4. Independent source+actualstatic/concreteGO1dd42692/a59bab2a. ONEnewactualcaps0 B observer08f279fd/monitor7dea77bf/package85b52f3e, fixedT1793706971/E1793707271 consumed/no renewal, normal1/10.642356824s terminal17e79131. TwoHTTP/fourmethods, fresh32-account opening and errNULL/931728CU/five-account simulation; no original/reference/native/sign/send/fee/rent/newfinancialHOLD. Actual3CPI semantics/full5poststates/event match, but RPC parsed/partiallyDecoded instructions differ from required compiled-index JSON: exact guardD098_exact_pool_transfer_mint_CPI_operands_order_stack. Review152f6e87/failure8f36c37d; not an observed economics/freshness/provider failure. No1s/.9/40/lifetime cutoff or20/11reservation reached, readinessUNKNOWN. MandatoryoldHOLDbody checks kept; oldsignedpacketcostreverification removed,11s chosen stress reservation isNOTa guaranteedSDKbound. No parserfix/retry. ONEstandalone sanitized diagnostic04837864/18200B linked at [pilot state](PIV1_PILOT_STATE.md). Freshopening460071243 confirms protected16/10SOLHWM/G0cash5983916600;4250000fees/130000held+370000reserve/1660000fee pool/1056640lockednonce unchanged. Next only exact simulation-representation reader correction+retainedactual regression/review, thenNEWdistinctqualification; no oldscope/proofadoption/newsecurityexception/Mainnet/mainpublication. M4OPEN_UNWAIVED/publicM5NOT_READY.

## D098 qualification STOP before RPC; actual upgrade remains FINALIZED — 2026-11-03 Europe/Warsaw

STOPPED/no active process. Sourcebaseline865bf53/containingcommitpublishes. D097nonce and8/8D095governanceFINALIZED/exactsameProgramData+approvedELF/protected16/10SOLHWM remain verifiedb279873e; stakingNOTSTARTED. ApprovedD0985-row client3208547f/owner482c454c/7-categoryHOSTd7bc80bb independently reviewed e84016af. ONEactualcaps0whole-original qualifier4db09e8f/monitorb7259f7f/scope single-stake-D098-readonly-a/package1f94226b consumed, fixedT1793673472/E1793673772 unchanged. Normal1/.278783935s/no signal/resource stop/orphan; zero Store/original/SDK/RPC/private-key/native/sign/send/fee/rent/newHOLD. Source graph lacks required tools/startup_manifest.oracle.json; actual guard refused BEFORE dynamic work. Original exception code/frame UNKNOWN (genericStop only); reconstructed singleton defect/actualfailure reviewedc3396a34, terminal6143f5c5/rootSTOP811db413. Timing/lifetime/Jito results NOTMEASURED. Next only new inert required-oracle pin/complete-static-graph check/safe fixed diagnostic and focused independent review; no failed-scope replay or second qualifier in this run. New distinct complete qualification still mandatory before live staking, ordinary1s/.9/40/20 unchanged/no governance exception inheritance.4250000confirmedfees/857native860Ed848sends/130000held+370000reserve/1660000fee pool/1056640lockednonce preserved. Exact retained evidence, review omissions and restart at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## Existing Program upgrade FINALIZED; one-stake D098 preparation OPEN — 2026-11-03 Europe/Warsaw

D097setup consumed, D095scopeB all8governance839–846 FINALIZED/normal0; sameProgram upgraded through existing4-of-6Squads. Final846slot459904662/readback459904693/fullPD892397SHAa34994d4/exactapproved798544ELFbeb0bd71+93808zero/Vault0authority/all16economicaccounts/10SOLprincipal-HWM confirmed. Buffer closed as approved upgrade effect; no repeat upload/governance. Independent actual closureb279873e/inventoryecb33950 verifies8originals/11NEW public signatures/32coherent37samples/noncechain/CPI4/214files33WAL196anchors. Actual4250000fees/857native860Ed848sends; new55000fees/6502400governancerent/4057441720Bufferrefund/G0cash5983916600; nonce1056640rent remainslocked. Old130000UNKNOWNheld+370000reserve/1660000remaining6mfee pool preserved, no newHOLD. Rejected unactivatedA/no-op hold72943df9 and actualB supplemental-shell incident9e682adb/e501e921 preserved; no retry. D098explicitapproved319d9303proposal/review7af2f615 accepts onlyONEinitial10SOLstake five-account simulation, three writable SOL poststates first fully observed aftereffect/no guaranteedundo; all14actualclosurechecks retained. Minimal client/owner correction/changedHOST/independentreview and ONE real ordinary1s/.9/40/20 qualification remain mandatory before separate1native1Ed1send/10000fee/rent0/300s/no-replacement liveGO. InactiveD098client3208547f/owner482c454c; ONEfocusedHOST PASS7categories/resultd7bc80bb/rootterminal4164e9fa, no realRPC/lifetime claim; independentsource/actualHOST review and one realqualification OPEN. StakingNOTSTARTED; D093–D097exceptions never inherited. Exact durable receipts/dispositions/newD098authority and next gates at [pilot state](PIV1_PILOT_STATE.md). Sourcebaseline50dc82f/containingcommitpublishes; M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## D095 complete initialized-nonce qualification PASS; governed live scope OPEN — 2026-11-03 Europe/Warsaw

STOPPED/safe boundary; source baseline2e31d39, this containing commit publishes. Dedicated corev6/0f08d673 plus unchanged SDK/backend/Store, one changed HOST PASS11categories/ba97cf16; failedA preserved. ONE actual caps0 qualification `upgrade-upload-preparation/governed-readonly-D095-nonce-common-a` PASS: complete2.192294840/2.147615815s, shared20.000146742s,4batches15methods, actual initialized nonce unchanged across three coherent37-account contexts, successful noncommitting839simulation3returned rows. Resultfec711f7/rootterminald32e92b7/normal0/323.758s; independent actual review002aca48 retains30files/3dirs/19evidence/4WAL/19anchors. Zero private signing/sends/fees/live rights. Helper-v4bca3 adds one whitespace to eliminate pre-RPC SyntaxWarning; ASTidentical/zero warnings/b18b831c, qualification reused without rerun/empty-stderr guard unchanged. UNBOUND ownerc32bc50a plus lexical projection sourceGO885a9147; exact live tuple NOT prepared/activated. D093/D094 full current/history/Node controls/receive3s/2.9target/native20 retained; D095 nonce lifetime839–846 only, no D096/D097 cadence or staking inheritance. Next independently review ONE fresh eight-operation scope8native/11Ed/8sends/55000fee/6502400rent/7200s/prospective857860848; no old originals/Store/proof/rights adoption. Prospective caps remain inactive; existing consumed scopes are unchanged.4195000fees/1056640separate nonce rent/130000held+370000reserve/1715000pool/849native849Ed840sends/10SOLHWM/alloldHOLDs preserved;836Writes/full798544Buffer complete,0/8governedFINALIZED/upgradeNOTSTARTED/stakingNOTSTARTED. Exact sources/receipts/restart at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## D097 isolated nonce setup FINALIZED; governed qualification OPEN — 2026-11-03 Europe/Warsaw

ONE focused HOST PASS8cases/review5287de26 and ONE actual caps0 qualification PASS: complete.389842396/.377936075s, real20s,144heightsSign/46Final/budget144, independent actual+budget9dc062d9. ONE separate reviewed live scope46e8ffec/GO5c934847 finalized exact two-System-instruction setup at459874065/signature2SdXSmoF…GH3TgSmN; readback459874069 confirms selected5fnA8B9…nonce/System80B/G0authority/1056640rent/5000fee, G0cash1933032280. Independent actual receipt/Ed25519/WAL/readback review20b0c716 confirms closure. Setup once/scope consumed; no replay or new writer.4195000confirmedfees/1056640separate nonce rent/130000held+370000reserve/1715000pool/849native849Ed840sends; oldHOLDs/836Writes/fullapprovedBuffer/10SOLHWM preserved. Currentcaps unchanged, future857/860/848 inactive. D097 isolation applies ONLY setup, not governance/staking. Next complete and independently qualify existing D095 governed nonce client against ACTUAL initialized account, then separate live GO for existing Squads4of6 upgrade;0/8governedFINALIZED/upgradeNOTSTARTED/stakingNOTSTARTED. Exact receipts, actual-review gate and restart at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## D096 client/HOST PASS; complete lifetime qualification HOLD — 2026-11-02 UTC

STOPPED/no active writer. Approved exact Node-only policya25ee026 implemented in inactive prepared clientv6/fff6ab80; ONE network-denied focused HOST run PASS11categories/result7804f25d/terminal284b6d11, independent source+actual review31f2e32f. Existing15+7tests/security evidence reused, no shared launcher/Store/backend/provider change. Local23.690594035s includes real20.000139621s,33Node-body deferrals/8full; real private owner/SDK/transport/capture prefix/simulation-sidecar costs omitted. Historical residuals produce only partial24.589494584s, not complete admission or a height bound. No before-send cutoff/Hfinal/qualified budget; credible whole-original headroom NOT demonstrated. FULL Node before actual Python RPC transport spawn remains required. No D096 RPC qualification/live scope/window/original activated; ONE real qualification remains unconsumed. Next gate is a concrete reviewed same-policy path with signing/durability/final admission and40-height headroom before qualification, not another speculative attempt. All1s/.9/40/20/full current-history-HOLD protections unchanged.836Writes/fullBuffer/10SOLHWM/4190000fees/130000held+370000reserve/1720000pool/alloldoriginalsHOLDs/caps preserved; newRPC/sign/send/fees/rent/reservations0. NonceNOTCREATED/governancequalNOTSTARTED/0governedFINALIZED/upgradeBLOCKED/stakingNOTSTARTED. Exact evidence and restart boundary at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## D096 approved; exact setup implementation and complete qualification OPEN — 2026-11-02 UTC

Exact founder approval of Node-only proposala25ee026 recorded asD096/DEC02c99 (directdc92a985/receipt0429791b), no conflict. Deferral ONLY exact Node BODY at explicit pure loadedSDK/WAL callbacks/private one-original proof/fresh full metadata; NodeFULLbeforeexec/native/send/finalizedterminalreopen and ALL other source/history/HOLD/current custody/WAL/account/financeFULL. Same1s/.9/40/20/425B/G0/nonce; no governance/staking inheritance. No active transaction writer/newRPC/native/sign/send/fees/nonce/live rights. ONEminimal derivative/changedHOST/independentreview/credibleheadroom/ONEdistinctcaps0qualification thenexactliveGO remain mandatory. PriorCFAIL consumed; oldDEC031b snapshot preserved separately from current02c99, no oldmanifest rewrite.836Writes/fullBuffer/10SOLHWM/4190000fees/130000held+370000reserve/1720000pool/alloriginalsHOLDs/caps unchanged; upgradeBLOCKED/stakingNOTSTARTED. Exact next gate at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## D095 source-only setup review complete; security decision OPEN — 2026-11-02 UTC

STOPPED/no new source change/test/RPC/qualification/sign/send/fee. Sourcev9 already places simulation/full preparation/SDK initialization before fresh blockhash; no sufficient authorized reorder demonstrated. Retained reference-to-raw-send28.348269832s/129heights exceeds110available; prior CFAIL21left/validTRUE remains, no new qualification or timing claim. ONE [inactive Node-only setup proposal](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/D095-one-time-setup-node-body-audit-cadence.proposal.md), SHAa25ee026, requires explicit founder security decision for current Node-body audit timing; ALL73historical bodies/other current controls FULL, NodeFULLbeforeexec/native/send/finalizedterminalreopen, ordinary1s/.9/40/20 unchanged. Private-signer confidentiality/transient/delayed-detection risks disclosed; no proven speedup/fit. Independent technical review55747578 = SECURITY_DECISION_REQUIRED, no implementation/liveGO. Next only decision on exact proposal; no old scope renewed.836Writes/fullBuffer/10SOLHWM/4190000fees/130000held+370000reserve/1720000pool/alloriginalsHOLDs/caps unchanged. NonceNOTCREATED/governancequalNOTSTARTED/0governedFINALIZED/upgradeBLOCKED/stakingNOTSTARTED. Exact restart/evidence at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## D095 simulation PASS; complete setup qualification FAIL / 21 heights left — 2026-11-02 UTC

STOPPED/no survivors/no further runtime attempt. Sourcev9/192a72d8 corrects only optional5-account simulation/strict validation; exact transaction and real6-account Clock admissions/ordinary1s/.9target/40/20/full audits unchanged. ONE changed HOST regression PASS7categories/review5fd63a0d, previous15 reused. ONE actual distinct caps0C/package d6ddd99f: simulation PASS (nonce80/G0authority/exactfee-rent-debit/300CU), beforeSignCOMPLETE0.720723719sPASS/132heightsleft; after20.000123s reserved envelope without native signer, beforeSendraw411242440/LVH411242461 gives21left,19shortof40, blockhash stillvalidTRUE. No RPCerror/expiry/established agefailure; final snapshot/cutoff/livebudget not reached. Actualreview0ecd7060 verifies34files/4dirs/24evidence/5WAL/24anchors; normalexit1/41.619292s/no signalsorphans, fullsuccessfulclosingauditNOTproved. Qualification placeholders are not signatures or financial reservations. NonceNOTCREATED/0governedFINALIZED/upgradeBLOCKED/stakingNOTSTARTED.836Writes/fullapprovedBuffer/10SOLHWM/4190000fees/130000held+370000reserve/1720000pool/counters/caps/alloldHOLDs unchanged; newfees-rent-reservations0. Review ONE [self-contained diagnostic](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/D095-simulation-account-limit-and-setup-lifetime-diagnostic.md), SHA63e81202, before selecting any distinct viable ordinary setup path; no blind retry or policy relaxation. Exact restart/pins at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication.

## D095 setup qualification FAILED before original; STOPPED — 2026-11-02 UTC

D095 recorded; approved report unchanged. Inactive setup v6/83cfe6de and ONE network-denied HOST run (15 focused categories PASS) independently reviewed fb312cba; governance nonce client/qualification remain incomplete. ONE actual caps-zero setup qualification B/package78aec0cd/source HEAD3024df8 stopped in preparatory simulation: SIX returned accounts requested versus RPC maximum FIVE (`-32602`, exact response d8aa4d82). No actual execution original, native/sign/send/once/reservation/fee/rent/nonce creation; support and complete 1-second/40-height admission remain UNKNOWN, not a timing failure. Independent actual review f59d4c6c binds19files/4dirs/WAL/anchors; normal exit1/8.837282s/no survivors. Full successful runtime closing audit NOT proved; preserved HOLD is not CLEAN. A uninvoked/B consumed, no retry or implementation after explicit prerequisite-failure STOP. Smallest later correction: simulate only five actual message accounts with strict poststate validation; actual admissions retain all six including coherent fresh Clock, ordinary1s/.9target/40/20/full audits. Requires focused regression/review/distinct qualification; no security-policy change. 836Writes/full approved Buffer; zero governed FINALIZED/upgradeBLOCKED/stakingNOTSTARTED. 4190000fees/130000held+370000reserve/1720000pool/10SOLHWM/alloldoriginalsHOLDs/caps unchanged; new fees/rent/reservations zero, prospective857/860/848 inactive. Exact evidence and restart boundary at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY; noMainnet/mainpublication.

## D095 approved; nonce setup ordinary-security gate OPEN — 2026-11-02 Europe/Warsaw

D095 exact reportcb07311e/reviewb9a092cb/directive488c763b/receipt389b5b35 verified, no conflict; only839–846 native-nonce lifetime exception, retained D093/D094 current/history/3s2.9target20native/HOLD. No setup inheritance: ordinary1s/40/full selected dependencies/finite independently reviewed G0 scope required. One actual public prerequisite read normal0,2nativeTLSbatches9methods/result65017e19/rootterminalbe80b2ca: proposednonce5fnA8B9cCfCfMrzoZqZAPLZt7CM3gy6F2mh4LxKspeSd absent, G0cash1934093920/rent80=1056640/exactunsignedsetupfee5000/425B; no initialized authorized projectnonce recorded, not globalabsence. Priorpre-RPCsyntaxfailure retained; no private sign/send/noncecreation/fee or governanceFINALIZED. SDK/policy drafts inactive/unqualified; next ONE setup qualification then exact setup GO/receipt, only afterward ONE actual initialized-nonce COMPLETE qualification and governed upgrade. Runtime nativeNonce support/qualification/setupfit OPEN.836Writes/fullBuffer/4190000fees/130000held+370000reserve/1720000pool/10SOLHWM/alloldoriginalsHOLDs/caps unchanged; prospective857/860/848 inactive. UpgradeBLOCKED/stakingNOTSTARTED/M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication. Exact restart/evidence at [pilot state](PIV1_PILOT_STATE.md).


## Corrected timing measured; nonce structurally fits; new mechanism decision OPEN — 2026-11-02 Europe/Warsaw

STOPPED/no writer or new RPC/native/sign/send/live qualification/fees. Observer-onlyf15701b7 corrected one shared20s envelope; ONE bounded kernel-network-denied timing invocation/four fixed-clock cases PASS, actual exclusive17.847600129+20.000115074+13.034652302=50.882367506s to final cutoff, local ages2.231650414/2.169225324. Representative retained history/current gates reused; frozen heights/unknown signer duration prove no conventional live fit. Independent actual reviewc3d7f236/inventory248a0dd7; no another real qualification justified. ONE public nonce assessment (first failed harness and one corrected run retained) confirms8unsigned messages<=693B/11unchangedslots; setupshape428B/80B, rent/support/setup fit UNKNOWN. Reviewd237ddc1; no nonce account/key/authority or policy activation. Current D087/D093/D094 unchanged; only next decision is the precise Testnet839–846 nonce-lifetime/recovery/outermessage proposal in [single review packet](PIV1_D094_LIFETIME_REVIEW.md), before implementation. Signed nonce may outlive window/nonce-fee failure effect; exact current/receipt/HOLD controls and future focused qualification still required.836Writes/fullBuffer/4190000fees/130000held+370000reserve/1720000pool/10SOLHWM/alloldoriginals/HOLDs preserved. Technicalcaps855/858/847 unchanged;857/860/848onlyprospective/inactive. UpgradeBLOCKED/stakingNOTSTARTED/M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet/mainpublication. Exact restart/evidence at [pilot state](PIV1_PILOT_STATE.md).


## D094 architecture reviewed offline; actual whole-original readiness OPEN — 2026-11-02 Europe/Warsaw

STOPPED/no newRPC/native/sign/send/qualification/tests. Source review explains36guards/40static audits and existing nested Store coalescing; all mandatory current/SDK/WAL/RPC/finaleffect boundaries remain. CONFIRMED observer fidelity defect: actual20s deadline contains final_admission+raw_capture, but caps0 observer allocated20s sleep afterward and capture outside. True A839 backend duration UNKNOWN; actualexpiry remains material. ONE recommendation is correct that measurement envelope within D087/D093/D094, no new policy exception; implementation NOT started because enough whole-original tail/headroom remains unproved. Limited Storebegin relocation/99file3MB same-call overlap do not demonstrate timing fit. Confirmed-bank/nonce alternatives assessed only, no bank/lifetime-policy change. Exact chronology/source pins/exclusive limits/next gate in [technical report](PIV1_D094_LIFETIME_REVIEW.md) and [pilot state](PIV1_PILOT_STATE.md).836Writes/fullapprovedBuffer/4190000fees/130000held+370000reserve/1720000pool/10SOLHWM/allHOLDs and consumed scopes preserved. UpgradeBLOCKED/stakingNOTSTARTED; noMainnet/mainpublication/M4waiver/publicreadiness.


## D094 focused implementation PASS; ONE real complete-path qualification FAIL — 2026-11-02 UTC

STOPPED/no survivors/new governed FINALIZED/native/sign/send/fees. Corec1c63243/helperec746308 implement only approved OLDmetadata intermediatecallback cadence; current-role precedence/proof/isolation/latch and mandatory full boundaries preserved. ONE network-denied focused HOST PASS13categories/16115retainedroles, review7d1ef660; unchanged evidence reused. ONE caps0 real whole-original qualification40de1165/monitor20ebdab8/package575a2896/exactGOa46284f8 failed `fresh_original_40heights`: beforeSignCOMPLETE2.065843527s<=2.9, validTRUE/73left; after REAL20.000123913s native-budget reservation (no native), beforeSendvalidFALSE/87expired/127shortof40, no accepted final cutoff. Reference411197284/LVH411197434, sign411197361, send411197521; prospective formula277 not qualified or installed. Normalexit1/226.941973wall/174.963450CPU/no guard/signal/orphan; successful full terminal historical closure not proved, HOLD/fullreopen required. No further qualification/campaign/live scope per explicit stop.836/836/full approved798544Buffer/G0/oldPD/economics/10SOLHWM confirmed at first admission; upgradeBLOCKED/stakingNOTSTARTED.4190000fees/130000held+370000reserve/1720000pool unchanged; A839/all old UNKNOWN/HOLD consumed records preserved; existing technical caps unchanged/prospective856859847 inactive. Exact source/result/review/stop boundary at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY; no Mainnet/main publication.


## D094 confirmed; complete-path qualification OPEN — 2026-11-02 UTC

Exact founder proposal-v2/01e56a3b approval40b01b48/228b5a4a and reviewff4da256 recorded as canonicalD094; no conflict/broader permission. Only839..846 OLDmetadata intermediatecallback cadence; afterBIND/preRPC/preNative-send/FULLhistorical boundaries/currentallchecks/3s2.9target40 remain. ExecutionSTOPPED; minimalimplementation/changedtests/independentreview/ONErealzeroeffectCOMPLETE-original lifetime qualification pending, conservativeadditionalpreSignbudgetmandatory. PASSfreshnessalone insufficient; STOPonfailure/no campaign.836/836/fullapprovedBuffer/10SOLHWM/4190000fees/130000held+370000reserve/alloldHOLDunchanged. Future856/859/847onlydistinctreviewedD087scope/no financialincrease/consumedrenewal; upgrade-stakingOPEN. Exact next gate at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet.

## A839 observed; whole-original lifetime security decision OPEN — 2026-11-02 UTC

STOPPED/no writer. ONE original-only public observation normal0 confirms expiry/current full35 Buffer-G0-oldPD-economics unchanged; statusNULL/receiptmissingresult means finality/fees/non-inclusion UNKNOWN, all130000held+370000separate preserved. Independent dispositiond0992a93 allows only conditional distinct-scope preparation, no liveGO; prospective technical856/859/847 does not renew oldrights or increase6m financial cap. ONE kernel-network-denied HOST diagnosis normal0/165.175757s/143.105480CPU; review8cbc5a6f/inventorye41157bd verify52files. Local aftercapture37.989509s includes diagnostic journal/cleanup, excludes actualRPC/native/privateowner; BIND.004222/VERIFY.057696 versus guarded2.602169/2.670038, Storebegin1.348798 alone does not establish adequate lifetime margin. Expectedexpiredfixture refuses beforeSend40; not a real qualification failure. Existing actualD0932.588816105sPASS reused unchanged. No sufficient D093-preserving reorder demonstrated; no production correction/newlive attempt. ONE inactive proposal-v2/01e56a3b (independent reviewff4da256) requests oldPUBLIC metadata-sweep deferral only at intermediatepureSDK/WAL callbacks, preserving all CURRENT checks/afterBIND/preRPC/preEffect/FULLterminal audits/3s40. Explicit new founder security decision required; no fitpromise/currentstaticbyteexception/stakinginheritance.836/836/fullapprovedBuffer/4190000fees/10SOLHWM preserved; upgradeBLOCKED/stakingNOTSTARTED. Exact evidence/proposal/next gate at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet.

## D093 qualification PASS; actual governed A839 lifetime HOLD — 2026-11-02 UTC

Execution STOPPED/no survivors;836/836 Loader Writes/full approved798544-byte Buffer complete. ONE actual governed invocation signed839 but before_send refused `fresh_original_40heights`: initial411144213/LVH411144363, before_sign411144304 validTRUE/59left, before_send411144397 validFALSE/34expired. No controlled send/newFINALIZED/receipt; fee/finality remain UNKNOWN, no inferred3s failure or precise unretained timing. Passing COMPLETE caps0 admission2.588816105s remains distinct from whole-original live readiness. Independent actual reviewd48413cd/inventoryba67ab3d verify35namespace/19evidence/5WAL/19anchors/oneNEWsignature; full Buffer/G0/oldPD/economics unchanged at retained459743182. Worker-9; successful full terminal closure UNKNOWN/interrupted. All consumed controls/originals/HOLDs preserved; no retry/newRPC.838finalized/4190000confirmedfees/848native-Ed/839sends;130000held including new5000UNKNOWN,370000 separate reserve,10SOLprincipal/HWM protected. Existing mission caps leave7native/10Ed/8send, not eight fresh originals. Upgrade/staking remain OPEN. Next only bounded original839-signature read-only observation, then required full reopening/disposition and independently reviewed lifetime correction/scope; no automatic replacement or security relaxation. Exact controls, evidence, reviews and limits at [pilot state](PIV1_PILOT_STATE.md). D087/D093 standing; M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet.

## D093 actual COMPLETE readonly admission PASS — 2026-11-02 UTC

ONE real distinct caps0 qualification completed final cutoff2.588816105s<=2.9,3s margin.411183895; validTRUE/fee5000QUOTE/height411132079 leaves71/contextClock459730607/native35/fullBuffer-oldPD-state verified. Normal0/222.360593wall/185.328427CPU/no signal-guard-orphan/survivor; zero private/sign/send/fees/newHOLD. Actual reviewc52778e5/inventoryc1f42474 verify19namespace/8evidence/1WAL/8anchor and required public closing audits. Focused hostPASSae541969/unchanged tests reused. Sourcecorec5fe5b7c/helper32f5/predicate7f8b/RO8f3a/monitor6a094/sourceGO33296b4d/exactGO20263f77. Consumed RO never becomes live authority or whole-original/native readiness; observed71 heights does not guarantee both live admissions. Next ONE independently reviewed distinct8-governed-op scope underD087/D093 with fresh expiry/identity/Buffer/balance/finance/40/3/current/private-native/atmostonce gates; no new framework or routine founderapproval. Upgrade/stakingNOTSTARTED.836/836/fullapprovedBuffer/10SOLHWM/4190000fees/125000held+370000reserve/caps unchanged. Exact proofs/next boundary at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet.


## D093 confirmed; implementation/real qualification OPEN — 2026-11-02 UTC

Founder approved exact proposala5208fdf, durably recorded directive642b2035/receipt7a7d0729 and canonical D093. Only839..846: one fulloldbody proof beforefreshblockhash acrossBOTHadmissions, freshcompleteoldmetadata/allcurrentchecks, fullpreFINALIZEDterminal/reopen,3sreceive/ONEactualcomplete<=2.9squalification/40heights. No stakinginheritance/furtherrelaxation/consumedrenewal. ExecutionSTOPPED; minimalimplementation/focusedtest/independentreview/ONEnewrealcaps0qualification pending. Policy is notliveGO; oldofflineageFAIL notreadiness.836/836/fullapprovedBuffer/upgrade-stakingNOTSTARTED/10SOLHWM/4190000fees/125000held+370000reserve/caps unchanged. Exact paths/next gate at [pilot state](PIV1_PILOT_STATE.md). M4OPEN_UNWAIVED/publicM5NOT_READY/noMainnet.


## ONE offline admission comparison STOP; security proposal INACTIVE — 2026-11-02 UTC

**Execution STOPPED; upgrade/staking NOT STARTED.** Reviewed same-guard dedup candidate retains D092 FULL afterBIND/current checks/1s40. ONE kernel-network-denied baseline/candidate session completed293.033534wall/257.997292CPU/no signal/guard/survivor; focused cache test PASS. Real24433files/3148758563bytes; afterBIND preadmission22.646528→15.526271s, synthetic capture→HOSTresponse32.657142→21.926450s. BOTH actual age() refusals; receive→caught4.831772→2.199159s includes refusal cleanup, NOT completed cutoff; final_admission/live40heights/100msmargin unqualified. Callback guard timing noncoverage documented, no inferred durations. No further RPC/test/live attempt. ONE inactive8-governed-operation proposal requests preblockhash FULL old-body proof for both admissions plus3sreceive/2.9squalification; explicit new risks require founder decision, not implemented or covered by D092. Source review84899d04/actual reviewd7bd5c38/focusedfc5e664b/resultad46efbb; exact paths/hashes/limits/next gate at [pilot state](PIV1_PILOT_STATE.md).836/836Writes/fullapproved Buffer/10SOLprincipal-HWM/4190000fees/125000held+370000reserve/1725000pool/all consumed evidence unchanged. M4 OPEN_UNWAIVED/publicM5 NOT_READY/noMainnet.


## Ordering fix host PASS; ONE actual RO-C FAILED — 2026-11-02 UTC

**Execution STOPPED; upgrade/staking NOT STARTED.** Coref6d22b84 moves eligible full preoriginal preparation before SDK/latest, consumes private preparation once into fresh exact original; mandatory FULL pre-admission afterBIND/currentsource-Node-WAL/1s40/finalizedterminal gates retained. Corrected focused host fixture PASS0.258466s; initial missing-latch extraction failure preserved, no production fix/unchanged-suite replay. ONE distinct caps0 C normal exit1/163.337526wall/147.382813CPU/no signal/guard/survivor. Fee5000 quoted, originalvalidfalse, height411106866>lastvalid411106846 by20; recorded compound fresh_original_40heights. Receive→refusal2.009139s; postreceive currentguard1.952255s alone exceeds necessary1s, nested source-Node-artifact0.436680s/oldidentity-inventory0.793390s DO NOT SUM. Full account view/age/finalcutoff not reached or qualified. No further attempt/optimization/RPC/live scope.836/836ELF/fullapproved Buffer retainedX;10SOLprincipal-HWM/4190000confirmedfees/125000held+370000reserve/1725000pool/caps855858847 and all original uncertainty unchanged. Exact sources/reviews/timings/evidence/next boundary at [pilot state](PIV1_PILOT_STATE.md). D087/D092 unchanged; M4 OPEN_UNWAIVED/publicM5 NOT_READY/noMainnet.


## D092 host PASS; actual RO-B FAILED on expired blockhash — 2026-11-02 UTC

**Execution STOPPED, upgrade/staking NOT STARTED.** D092 core1b9a62d4/helper7ae2e0e8 private original/admission historical proof implemented and independently reviewed; ONE changed-path actual-core/helper host fixture PASS0.352619s/network+subprocessDENIED, unchanged source-bound gates reused. ONE distinct caps0 RO-B normal exit1/no SIGKILL/guard/survivor:303.499575wall/276.799891CPU within600CPU/900wall. Actual reference last-valid411097929; subsequent coherent35 response height411098394/original invalid/feeNULL. No final cutoff or1s/100msmargin proven;2.4329466receive-to-refusal is not admission, fullcurrent view not admitted. No more attempts/optimization/RPC or live scope.836/836ELF/fullapproved Buffer remain confirmed by retainedX;10SOLprincipal-HWM/4190000fees/125000held+370000reserve/1725000pool/caps855858847 unchanged. Recommended next correction: move heavy independent pre-original audits before fresh blockhash capture/binding, keeping full audit boundaries/current checks/1s40; no consumed reference reuse and no claim this alone qualifies1s. Exact sources/reviews/retained evidence/limits at [pilot state](PIV1_PILOT_STATE.md). D087/D092 valid, no staking inheritance/Mainnet; M4 OPEN_UNWAIVED/publicM5 NOT_READY.


## D092 exact approval recorded; qualification still OPEN — 2026-11-02 UTC

**CONFIRMED founder policy approval, not execution readiness:** D092 permits only8governed839..846 historical-held body audit timing exception under exact v2e8fbe5bd/approvalf3698ceb. Full preoriginal/preRPC/preFINALIZEDterminal audits, fresh current/source/Node/controls/WAL/anchor/dynamic checks and1s40 remain; no staking/Mainnet inheritance. Minimal implementation + ONEchanged-host test/independent review/newdistinctRO-B/100msmargin are pending.836/836Writes/fullapproved Buffer retained; upgrade/staking NOT STARTED.10SOLprincipal-HWM/4190000fees/125000held+370000reserve/1725000pool/caps855858847/all consumed evidence unchanged. Exact scope, paths and next gates at [pilot state](PIV1_PILOT_STATE.md) and [D092](PIV1_DECISIONS.md). M4 OPEN_UNWAIVED/publicM5 NOT_READY.


## Offline CPU diagnosis complete; governed policy decision OPEN — 2026-11-02 UTC

**Upload CONFIRMED836/836; upgrade/staking NOT STARTED, execution STOPPED.** ONE network-disabled diagnostic reproduced CPU120 exhaustion:120.552297CPU/136.630993wall; no kernel kill-reason proof, old RO-A cause stays UNKNOWN. Intentional pre-RPC refusal reached, SCOPE→HOLD durable, kill during subsequent full-history cleanup; no RPC/original/once/sign/send/fee. Seven later full historical passes took8.153127..8.678403CPU each, actual SDK action0.168481wall. Actual reviewc435e4f4 binds13files/source/rusage; source reviewae8f2ce0 confirms post-response capture/final guard still force a full historical pass before1s. CPU-only increase or same-boundary dedup cannot establish readiness; no futile new qualification/production change/tests. ONE INACTIVE8-governed-operation timing proposal v2e8fbe5bd requires explicit security decision for historical/old-held body rehash deferral possibly detected aftereffect; all current/source/Node/WAL/anchor/dynamic checks/1s40 remain, no staking/Mainnet inheritance. D087 standing mandate unchanged.4190000fees/125000held+370000reserve/1725000fee pool/855858847caps/protected10SOLprincipal-HWM/all consumed scopes unchanged. Exact paths, hashes, policy and next step at [pilot state](PIV1_PILOT_STATE.md). PublicM5 NOT_READY/M4 OPEN_UNWAIVED.


## Governed read-only pre-RPC STOP; full upload unchanged — 2026-11-02 Europe/Warsaw

**CONFIRMED complete836Writes/798544approved bytes/0remaining, upgrade/stakingOPEN.** ONEcaps0probe endedSIGKILL-9/134.844776s, no root signal/guard/survivor.9files/1SCOPE/1anchor, no controlled RPC/reference/result/failure/once/sign/send; CPU120 causation plausible, not proven without rusage/kernel cause. No1s cutoff/provider failure measured. Actualreview9b76d409/inventorybe330ada preserve interrupted expired controls/namespace and all oldholds; no retry/newscope followed.4190kfees/847nativeEd839send/125kheld+370kreserve/1725kpool and855858847caps unchanged;10SOLprincipal-HWM protected. Next ONEbounded no-network CPU/stage accounting in existing observer/supervisor before any newcaps0 qualification; no policy relaxation or routine founder approval. Exact proof/paths/limits at [pilot state](PIV1_PILOT_STATE.md). PublicM5 NOT_READY/noMainnet.


## X CLEAN839: complete approved ELF Buffer — 2026-11-02 Europe/Warsaw

**CONFIRMED836ELFWrites/0remaining/full798544payload SHA exactlybeb0bd71…1819.** X762..838 finalized77 new Writes/385000fees incl final284, CLEAN839/no nextoriginal/no newHOLD/no survivors. V/W/X277 newWrites since U-stop. Actual review0a7b03f2/inventory0744e57b/CLEAN873808f5 verify77new Ed+exactreceipts once/2237files309WAL2259namespace/231compressed+1nativeBuffer/693normaldecoderrecords; oldcrypto/decoder/tests reused. DATAa7131ea0/fullapproved+zero0/sameLoaderG0/contextClock459669158 source-bound, not independent Clock plaintext.4190000confirmedfees/847nativeEd/839send;125000held+370000reserve/1725000remaining pool/855858847caps unchanged. U562/all prior uncertainty and10SOLprincipal-HWM protected; consumedrights remain consumed. Existing ProgramData upgrade/realstaking stillOPEN, no claim that uploaded binary is active. Next ONE distinct reviewed caps0 governed common-cutoff observation; originalnonLoader1s/full-audits/40 remain, no Loader20/3 extension. Source+ONE host PASS is not measured live readiness. After exact gates:8govops11slots55kfee6502400rent via sameSquads4-of-6, then scoped10SOLstaking. Exact state/hashes/paths at [pilot state](PIV1_PILOT_STATE.md). Public M5 NOT_READY/noMainnet.


## W CLEAN762:100 new Writes,759 confirmed /77 remaining — 2026-11-02 Europe/Warsaw

**CONFIRMED actual progress/no new HOLD:** W662..761 finalized100 fresh Writes/500000fees, CLEAN762/no next original/survivors.759ELFWrites/77remaining/725604approved+72940zero; DATAc48b809e/payloadfcd10d3e/contextClock459660254 source-bound, not independent Clock plaintext. Actual review2588b348/inventory3f25fd45/CLEANc4feb794 verify100new signatures+receipts once,2910files401WAL2932namespace/300compressed+nativeopeningBuffer/900decoderrecords, no oldcrypto/decoder/tests rerun.3805000confirmedfees/770nativeEd/762send;125000held+370000separate reserve/2110000remaining fee pool/855858847caps unchanged. W consumed, U562/all prior uncertainty and protected10SOLprincipal-HWM preserved. Next distinct reviewed X77 with complete[V,W] reopening, then full Buffer/same Program Squads4-of-6 governed upgrade under original1s/full-audit rules and actual staking; no Loader20/3 extension. Inactive governed source/host fixture is not live readiness. Exact paths/hashes/guards at [pilot state](PIV1_PILOT_STATE.md). Full upload/upgrade/staking OPEN; public M5 NOT_READY/no Mainnet.


## V CLEAN662:100 new Writes,659 confirmed /177 remaining — 2026-11-02 Europe/Warsaw

**CONFIRMED actual progress; no new HOLD.** U562 expired observation/current native35 with valid Clock/conditional independent disposition passed; original fee/finality remain UNKNOWN5000. Retained old Clock-null diagnostic confirms correct address/IDs/order and raw null, physical cause UNKNOWN. V562..661 finalized100 fresh Writes/500000fees then CLEAN662, verified Buffer630004approved+168540zero (DATA d8bcbef4/payload543ed70f); cumulative3305000fees/670native-Ed/662sends.125000held+370000separate reserve unchanged/2610000remaining fee pool;855/858/847 caps exact against remaining177Loader+8governance/11slots. Root/worker normal0/no survivors;1745.769s/peak590688256/free9602666496. Final actual review v2f12bfdc2/inventory661a978d verify100new signatures+receipts/2910files401WAL2932namespace/300compressedBuffer900decoderrecords+native35opening, old561crypto/tests reused. D09120/3/40 unchanged. Measured public metadata exceeded4MiB; narrowly reviewed8MiB current-package-only correction and ONE combined fixture PASS20.127s, all other resource/security bounds unchanged. Exact U562 reservation/disposition/Clock evidence/source-host-concrete reviews/CLEAN935436d7 and next distinct W662..761 gates at [pilot state](PIV1_PILOT_STATE.md). Same Program/Buffer/Squads4-of-6/10 SOL principal-HWM protected; no new rent/funding/authority/economic/Mainnet effect. Full upload/upgrade/real staking OPEN; public M5 NOT_READY.


## U stopped after78 new Writes: signed562 / missing Clock — 2026-11-02 Europe/Warsaw

**CONFIRMED559 ELF Writes /277 remaining, next562 / offset534404; execution STOPPED, U NONCLEAN/consumed.** Source2772c12; containing commit publishes this outcome. D09120/3/40/max100 implemented/reviewed; ONE focused fixture PASS20.379s, unchanged transport/qualifications/tests reused. U484..561 finalized78 Writes/390000 new fees; cumulative2805000 confirmed/570native-Ed/562sends. Signed/native-complete562/SEND_INTENT refused before controlled send: actual publicguard `ValueError/zstd_full_account_encoding_extent` because full3 RPC returned NULLClock. Two normal G0/Buffer decoder outputs, no Clock launch/complete current admission. Transport21.002962285s also>20, but age guard was not reached; final cutoff/receive predicate/physical cause UNKNOWN. No retry/newscope/post-HOLD RPC. Independent review3a381068/inventory3c55a8a2 verify78receipts/79newsignatures/2291files317WAL2311namespace/236Bufferbindings707decoderrecords, no oldcrypto/decoder replay. Exact Buffer534404approved+264140zero/DATA37154a57/payload3119e985; latest partial459629647 has NULLClock, last complete3context459629622/latest Clock plaintextUNKNOWN. Root1/worker-9/no survivors/no CLEAN/full terminal audit proof.125000held(40000+85000)+370000separate reserve/3110000remaining fee pool; oldU570/2810000reserved counters and all priorT484/S472/R460/O332/etc holds immutable. Current854/857/847caps unchanged; future remaining work would require855/858/847, not granted here.10 SOL principal-HWM protected; no new rent/funding/authority/economic/Mainnet effect. Exact original/reviews/state and next original562-only read-only recovery at [pilot state](PIV1_PILOT_STATE.md). Full upload/same Program Squads4-of-6 upgrade/real JitoSOL staking remain OPEN; public M5 NOT_READY.


## D091 policy and T484 expiry observation; fresh continuation gates OPEN — 2026-11-02 Europe/Warsaw

**CONFIRMED481 Writes /355 remaining, offset459836; no new Write or active executor at this boundary.** Explicit founder D091 approves only remaining canonical Loader20-second request-start/unchanged3-second receive/40-height/max100 boundaries. Additional state/lifetime staleness risk disclosed; all current integrity/original/signature/financial/durability/at-most-once/HOLD checks and non-Loader controls remain. ONE exact T484-signature/full35 observation proves expiry at height411023149 and unchanged Buffer/authority/economics/10 SOL principal-HWM; statusNULL/malformed missing-result-and-error receipt leaves finality/fees UNKNOWN. Independent five-file review0d0ea19d and manual disposition10eff6e9 preserved; old T signed HOLD/once/window/reservations remain consumed.2415000 confirmed fees/120000 held+370000 separate reserve/3505000 remaining fee pool. Prospective854native/857Ed/847send budget corrects one consumed slot under D087 without changing6m financial cap or old rights. U484..583 preparation/source/changed-path/inert/concrete/runtime GO still OPEN; no live trigger from policy alone. Existing transport/unchanged qualifications reused, no framework or unchanged-suite rerun. Exact identities/evidence/next action at [pilot state](PIV1_PILOT_STATE.md). Full upload/governed upgrade/real staking OPEN; public M5 NOT_READY/no Mainnet.


## T stopped after 12 new Writes: signed T484 request-age HOLD — 2026-11-02 UTC

**CONFIRMED:481 ELF Writes /355 remaining, next484 / offset459836; execution STOPPED, T NONCLEAN/consumed.** Source `e20946c7929d2a8c8cdb841eaafd19b873eab1fe`; this entry's containing commit publishes the outcome on `integration/piv1-testnet`. S472 exact unsigned expiry/current-full35 observation and independent conditional disposition passed; its historical exit/non-send/fees/finality remain UNKNOWN and all old holds retained. ONE retained P339/R460/S472 examination found no supported correction; proven official native35/full3compressed route and unchanged qualifications reused, no split/provider/timing relaxation. T472..483 finalized12 fresh Writes/60000 fees; cumulative483 operations/2415000 confirmed fees/491native-Ed/484 sends. Signed/native-complete T484 with durable SEND_INTENT refused before controlled send: request13.005357054 seconds >10, receive3 predicate TRUE. Exact cutoff/cause/public non-send/later expiry/finality/fees UNKNOWN. Root normal1/worker-9/no survivors/no CLEAN/full runtime terminal closure UNKNOWN; no retry/new scope/post-HOLD RPC. Independent actual review `73a6beb147c3db2b9c85ef1ae7445208281286b2ae788c16266520fcd2697c00` / inventory `52c25fb66823e5290b6d815aa564880c2a3fc7c982dbfa131fdb8a9ad0e94d15` verify12 receipts/13 new signatures/459836 artifact bytes+338708 zero, all old471 facts/crypto reused.120000 held (40000+80000) +370000 separate reserve; remaining mission fee pool3505000. Existing853/856/847 caps remain immutable; remaining work would require854/857/847, so future exact technical disposition/finite-budget review is required, not granted here. ONE corrected changed-path host fixture passed18.573s after preserved fixture-comparator failure; source/inert/concrete reviews passed, no unchanged-suite rerun. D087/D089/D090 Loader10/3/40 unchanged; non-Loader controls preserved.10 SOL principal/HWM protected, no new rent/funding/authority/economic/Mainnet effect. Exact packets/state/reviews and next original-T484-signature-only read-only recovery action at [pilot state](PIV1_PILOT_STATE.md). Full upload/same Program Squads4-of-6 upgrade/real JitoSOL staking OPEN; public M5 NOT_READY.



## S stopped after12new Writes: unsigned472before-sign freshness HOLD — 2026-11-02 UTC

**CONFIRMED469ELFWrites/367remaining, next472/448364; execution STOPPED.** R460expiry/manualtechnicaldisposition and minimal853/856/847cap adjustment reviewed; R460signedUNKNOWN5000/alloldholds preserved. S460..471 finalized12freshWrites/60000fees on proven native route; cumulative2355000confirmed/478actualnativeEd/472sends. Before-sign472request12.905329483seconds exceeds10/receive3TRUE; no native dispatch, reserved479/2360000 distinct from actual478/confirmed2355000. New5000UNKNOWN retained:115000(40k+75k)held+370000reserve/3570000remainingfee pool; no furthercap shortfall against actualconsumption. One changedsourcefixture PASS17.213s/independent source-host-inert and concrete reviews, unchanged native/10-3-40/qualifications reused. Independent actual S review3ede9358/inventory57ce305a confirm12new signatures/receipts/448364+350180zero/fullBufferSHAacbf88e7, no oldcrypto/decoder rerun. Unsigned472has64zero signature bytes/no SEND_INTENT/queryable signature; newer exactClock plaintextUNKNOWN. Root1/worker-9/no survivors/no CLEAN/full runtime terminal closureUNKNOWN; exact evidence/newHOLD/currentstate and next readonly472expiry condition at [pilot state](PIV1_PILOT_STATE.md). No retry/provider/policy relaxation/newframework/Mainnet;10SOLprincipal-HWM protected, full upload/governed upgrade/realstaking still OPEN/publicM5 NOT_READY.



## R460 expiry confirmed; distinct continuation conditionally reviewable — 2026-11-02 UTC

**CONFIRMED read-only progress;457Writes/379remaining/436892prefix unchanged, execution inactive.** One original-signature-only native35 observation proves expiry410916337>410911956 and exact Buffer/authority/current Program/ProgramData/economics/10SOLHWM atcontextClock459510526. StatusNULL and malformed getTransaction missing result/error preserve fee/finalityUNKNOWN and R4605000held; R NONCLEAN/consumed/no normal worker exit/public non-send claim. Independent observation review686e24a7/manualRpolicyf309f77e/technicalreviewfd546dd1 bind exact evidence. NEW finite853native/856Ed/847send correct one consumed native/Ed slot; old ceilings/rights/reservations immutable,6mfee cap unchanged/2295000confirmed/110000held+370000separate reserve/3635000remaining. Loader/governance budgets separated; staking outside upgrade caps. Exact proofs and inactive S460..559 source/targeted-fixture/independent/runtime gates at [pilot state](PIV1_PILOT_STATE.md); no new Write/upgrade/staking/Mainnet or repeated qualification. PublicM5 NOT_READY.



## R stopped after21new Writes: signed460freshness HOLD — 2026-11-02 UTC

**CONFIRMED457ELFWrites/379remaining, next460/436892; execution STOPPED.** Q100CLEAN+R21give121new finalized Writes on unchanged proven official native35/full3compressed path, no split/private route or repeated qualification/tests. R439..459 finalized/105000fees, cumulative2295000confirmed/native466/send460; signed460before-send request14.968060912seconds exceeds10, receive3predicateTRUE. Final cutoff age/provider attributionUNKNOWN; no resend/replacement/newscope. R NONCLEAN/consumed, root1/worker-9/no survivors/full runtime terminal historical closureUNKNOWN. New5000UNKNOWN retained:110000aggregateheld+370000separate reserve, remainingfee3635000; oldP339/O332/all uncertainty and10SOLprincipal-HWM preserved. Independent actual review `2547f916f1c30d9c6b034d12ceb601fb5b54db2da159053848546d29dacba361`/inventory `24b8ecc6fe9db6755ac25e0a43f017657d7f26fffc03cd8df7eb9f4a885e4cd6` verify21receipts+22new signatures/fullBuffer436892+361652zero; latest exactClock plaintextUNKNOWN. Exact package/reviews/evidence and next original-signature-only observation at [pilot state](PIV1_PILOT_STATE.md). Full upload/existing Squads4-of-6 upgrade/realstaking OPEN; publicM5 NOT_READY/noMainnet/economic change.



## Q native upload CLEAN100:436ELFWrites/400remaining — 2026-11-02 UTC

**CONFIRMED actual progress, no new HOLD.** Restored exact proven official native full35 opening/compact3 compressed per-Write path, reused B qualification/P7 execution; no split/private route or repeated qualification. Q339..438 finalized100new Writes/500000fees then CLEAN439, verified prefix416816 of798544; cumulative438operations/444native/439sends/2190000confirmedfees. Q consumed, root normal0/1695.007604seconds/no guard/signals/survivors.105000held+370000separate reserve, oldP339/O332/all uncertainty and protected10SOLprincipal-HWM retained; mission fee pool3745000. New seed/custody integration independently reviewed and targeted fixture passed; unchanged tests/crypto/Bank/SBF evidence reused. Independent actual Q review `944079eb3913fa070db40ea3a68988b541afc687ffeb9634b71d7822715b1f85`/inventory `2947279b702c7f220be539313c3ca0854d6388a679fde7d7462fb9472e8e4065` confirm100new signatures/receipts and full closing state. Exact source/rights/CLEAN/actual closure and next reviewed native R439..538 gates at [pilot state](PIV1_PILOT_STATE.md). No new funding/rent/authority/economic/Mainnet effect; full upload, governed upgrade and realstaking remain OPEN, publicM5 NOT_READY.


## D full35 split opening STOP: seven returned contexts are not equal — 2026-11-02 UTC

**CONFIRMED336ELFWrites/500remaining; execution STOPPED.** Narrow current35 seven-by-five adapter/derived admission/raw retained replay passed ONE focused offline fixture0.817899778seconds and independent source/host/inert reviewb4c1c368; historical helper and unchanged evidence reused. ONE actual new caps0 D qualification returned valid HTTP200/full35values/API4.4.0 but firstfour slots459478622 versus lastthree459478627; exact-slot guard refused before derived snapshot/original/latest/final admission. Actual2HTTP8methods/no retry;9.9/2.9/40 readiness UNKNOWN, opening timing is not final-cutoff timing. Root174193 normal1/20.651668seconds/no guard/signals/survivors;11sidecars/2records/root evidence preserved, D consumed. Independent actual review01dfd85d/inventory676cd2f3 bind all21 namespace files. No new signing/send/fees/rent/funding, Write, upgrade or staking. Last verified321216-byte prefix/context459460368,1690000confirmedfees/344native/339sends,105000held+370000separate reserve,10SOLprincipal-HWM and allP339/O332/prior uncertainty unchanged. Exact proofs and remaining same-finalized-slot/full-admission requirement at [pilot state](PIV1_PILOT_STATE.md). No endpoint/plan/slot/freshness change, new scope or Mainnet operation; publicM5 NOT_READY.


## C existing transport qualification STOP: full35 refused by five-account plan limit — 2026-11-02 Europe/Warsaw

**CONFIRMED336ELFWrites/500remaining; no new Write or upgrade/staking.** ONE reviewed caps0 C qualification on ONE existing private raw TLS path returned HTTP200/exactTestnetgenesis then explicit RPC−32615/getMultipleAccounts limit5 for required full35 opening. No fresh account response, unsigned reference, final cutoff or9.9/2.9/40 margin qualified; generic preserved HOLD `RPC_missing_malformed_UNKNOWN` has this concrete retained capability cause. Root172866 normal1/20.185356seconds/no guard/signals/survivors; no retry, split, mixed route, endpoint switch or new scope. Five sidecars/two records retained, C consumed. Independent actual STOP review21a358a9/inventory9d98f7a9;17 namespace files preserved. Source/host/inert reviewf384ad4b and ONE changed offline wiring fixture PASS; old historical-read regression/B qualification/unchanged suites/crypto/decoder evidence reused. Same last-verified321216-byte prefix/context459460368, nextlogical339;1690000confirmedfees/344native/339sends/105000held+370000reserve/10SOLprincipal-HWM preserved; P339/O332/all old UNKNOWN-HOLD untouched. No fresh current-state claim, native/sign/send/fee/rent/funding/economic/Mainnet effects. Full checkpoint/evidence and precise future full-account compatibility condition at [pilot state](PIV1_PILOT_STATE.md); publicM5 NOT_READY.

## P stopped after7 new Writes; request15.227seconds exceeds10 — 2026-11-01 UTC

**CONFIRMED336ELFWrites/500remaining**, Buffer321216candidate+477328zero/context459460368;1690000confirmedfees/native344/send339. Corrected bounded128MiB reads and ONE actual D090 B qualification passed; actual reviewed P finalized7new332..338 then339unsigned before-sign HOLD. Request10predicateFALSE/receive3TRUE; measured request→response15.226963766seconds alone exceeds10. Exact final age/provider attribution UNKNOWN.339fee/finalityUNKNOWN5000 retained,105000aggregateheld+370000reserve; no native/send339/signature to query. P NONCLEAN/consumed, owner1/worker-9/no survivors; terminal historical close UNKNOWN. Independent222file/32raw/7receipt/7newsignature closure and smallest bounded RPC-path condition at [pilot state](PIV1_PILOT_STATE.md). No retry/newscope/optimization/unchangedtests/Mainnet; protected10SOLprincipal-HWM retained without fresh closure vault read. Full upload/governed upgrade/realstaking OPEN; publicM5 NOT_READY.

## D090 restored read bounds and fresh B qualification PASS; continuation preparation — 2026-11-01 Europe/Warsaw

**CONFIRMED component/real-file fixture/ONE actual caps0 PASS.** B complete request0.955728387/receive0.213534836seconds, margins9.044271613/2.786465164 under10/3; full public historical closure passed. Current Buffer314524+484020zero/G0/authority/rent verified atcontext459454516, no effects. Old failedA/O332/all prior originals/HOLDs/100000+370000 remain;329Writes/507remaining/10SOLprincipal-HWM protected. Existing bounded128MiB default restored, explicit controls unchanged; no unchanged-suite/crypto/decoder rerun or framework. Actual reviewb796/inventory3a73 and exact source/next independently reviewed P100 gates at [pilot state](PIV1_PILOT_STATE.md). Continue user mission after safe gates/CLEAN, not stop after fix. Full upload/governed upgrade/realstaking remain OPEN, publicM5 NOT_READY; no Mainnet/economic change.

## D090 qualification refused before RPC; actual timing UNKNOWN — 2026-11-01 Europe/Warsaw

**CONFIRMED technical STOP, no new Write.** ONE new caps0 reader normalexit1/0.521095seconds with `file_bound` before Store/run/RPC/once/original/sign/send. New wrapper wrongly narrows default historical reads128MiB→2MiB; exact offending path/type/size UNKNOWN. Focused fixture PASS/source review missed this compatibility defect;10/3 margins and full historical opening NOT qualified. All7 files/independent STOP review/inventory preserved; no retry/newscope/source correction.329Writes/507remaining/314524prefix/1655000confirmedfees and O332/all prior UNKNOWN-HOLD/100000+370000 unchanged. D090 policy valid Loader-only10/3/40, no new active rights. Minimal recommended correction and exact evidence at [pilot state](PIV1_PILOT_STATE.md). Protected10SOLprincipal/HWM unchanged without fresh chain read; full upload/governed upgrade/realstaking OPEN, publicM5 NOT_READY/no Mainnet.

## D090 receive3second Loader policy approved; actual readiness OPEN — 2026-11-01 Europe/Warsaw

**CONFIRMED PROVISIONAL TESTNET ONLY policy, no new Write.** Remaining507canonical LoaderWrites332..838/existing Buffer from314524:receive3seconds/request10seconds/40height, unchanged full batch audits/current controls. O332/all prior originals/HOLDs and100000+370000 preserved;329Writes/507remaining,10SOLprincipal/HWM protected. Minimal changed-path review/tests and ONE fresh caps0 qualification OPEN, then distinct reviewed finite continuation/full historical reopening/current-state gates. Exact D090 authority/evidence and next action at [pilot state](PIV1_PILOT_STATE.md). No unchanged-suite/launcher/optimization campaign; upgrade/staking/public readiness remain OPEN/NOT_READY; no Mainnet.

## O material receive-age HOLD after30 new Writes; STOPPED — 2026-11-01 Europe/Warsaw

**CONFIRMED329ELFWrites/507remaining**, full Buffer314524candidate+484020zero;1655000confirmedfees/337native/332sends. O302..331 finalized; signed332 refused before controlled send with request10second predicateTRUE/independent receive1second predicateFALSE. Actual transport0.925926178seconds; exact refusal age/local overrun source UNKNOWN. O NONCLEAN/consumed, owner1/worker-9/no survivors; terminal full historical audit completion UNKNOWN. No next scope or live retry. Original-only public observation proves expiry/exact Buffer/G0cash1936628920, but statusNULL/malformed missing-result-and-error receipt leaves fee/finalityUNKNOWN.100000aggregateUNKNOWN/held plus370000reserve preserved, including every earlier original/HOLD; principal/HWM10SOL protected by Loader account isolation, without a new closure vault readback. D089 remains Loader-only PROVISIONAL10/1/40 and batch historical audits; no other security boundary changes. Exact receipts, independent909file/125record/30receipt/31signature closure, source/test reuse and smallest bounded condition at [pilot state](PIV1_PILOT_STATE.md). Full upload/governed upgrade/realstaking OPEN; M4 OPEN_UNWAIVED/publicM5 NOT_READY/no Mainnet or economic change.

## D089 ONE actual readonly admission PASS; fresh live scope OPEN — 2026-11-01 Europe/Warsaw

**CONFIRMED component/changed-fixture/actual caps0 PASS, no new Write.** Complete cutoff0.887927seconds/receive0.179513seconds, margins9.112073/.820487 under10/1; full source/history/held opening+closure and Buffer prefix285844/context459426425/G0cash1936778920 checked. Actual independent e3eaad3e/inventory2ad9c5b2; namespace/once/unsignedreference consumed, no replay.299Writes/537remaining, N302allpriorUNKNOWN/HOLD/95000+370000/10SOLprincipalHWM preserved. New finite reviewed technical budget derivation851native854Ed847send/6mfees does not renew old rights; O302..401 integration/source/authority/runtime gates OPEN. Exact receipts and next bounded step at [pilot state](PIV1_PILOT_STATE.md). Upgrade/staking remain OPEN; publicM5 NOT_READY/no Mainnet or exception outside LoaderWrites.

## D089 simplified Loader policy approved; actual readiness OPEN — 2026-11-01 Europe/Warsaw

**CONFIRMED PROVISIONAL TESTNET ONLY policy, no active Write scope.** Remaining537canonical LoaderWrites:10second request/1second receive/40height, full static/history/held-body audits at bounded max100Write batch opening/closing, explicit historical-corruption-after-effect risk; current controls unchanged. Independent implementation/changed-path and ONE distinct readonly qualification gates OPEN.299Writes/prefix285844 and95000+370000 preserved; N302/all prior HOLDs consumed,10SOLprincipal/HWM intact. Exact authority/results at [pilot state](PIV1_PILOT_STATE.md) and D089. No upgrade/staking exemption, Mainnet or publicM5 readiness.

## Corrected read-only qualification refused: RPC transport5.978seconds — 2026-11-01 UTC

**CONFIRMED material gate STOP; actual margin NOT qualified.** Shared client correction21ed015f/changed fixture reviewed, but ONE caps0 fresh attempt exceeded2seconds before response receipt (5.977553seconds); predicate requestFALSE/receiveTRUE, observed0.142557seconds postreceive, final cutoff not reached. No retry/newscope/endpoint or optimization campaign. Fresh Buffer285844+512700zero/authority/finances checked; no new signatures/transactions/fees.299Writes/537remaining and N302/all priorUNKNOWN/HOLDs unchanged,95000+370000 preserved. RO once/window/evidence consumed; exact actual review/inventory and next bounded condition at [pilot state](PIV1_PILOT_STATE.md). Protected principal/HWM10SOL retained; full upload/upgrade/realstaking OPEN, publicM5 NOT_READY/no Mainnet.

## N302 measured selection/audit correction reviewed; caps0 qualification next — 2026-11-01 UTC

**CONFIRMED technical component, no new Write/live-margin claim.** One valid offline diagnostic measured final public validation0.646086seconds; fixed client21ed015f freezes exact selection inputs before RPC, retains all final actual identities/inventories/current audits, removes only duplicate final authority/WAL audits with a strict ready/nonbusy guard. One changed mutation fixture PASS; independent review bcc505ef. Invalid first analytical extraction preserved; no unchanged suite or optimization campaign. Next ONE fresh before-send caps0 qualification must pass request<=1.9seconds/receive<=0.9seconds before any independently reviewed new Write scope. Retained299Writes/537remaining, N302signedUNKNOWN/HOLD and95000+370000 preserved. Direct founder mission continues after safe CLEAN batches toward full Buffer/Squads upgrade/real10SOL staking; see [pilot state](PIV1_PILOT_STATE.md). Principal/HWM10SOL intact; publicM5 NOT_READY/no Mainnet.

## N material freshness HOLD after19 new Writes; STOPPED — 2026-11-01 UTC

**CONFIRMED299Writes /537remaining**, Buffer285844candidate+512700zero;1505000confirmedfees/native306/send302. N283..301 finalized; signed N302 stopped before send dispatch with both fixed predicates false (request2seconds AND receive1second), unchanged `fresh_sample_aged_HOLD`. Original-only public observation proves expiry, statusNULL/missing-malformed receipt; N302 fee/finalityUNKNOWN/5000held.95000aggregateUNKNOWN/held plus370000reserve preserved, including all M283/K241/older scopes. N NONCLEAN/consumed, no active writer/retry/new scope; exact evidence, uncertainty and bounded next condition are at the top of [pilot state](PIV1_PILOT_STATE.md). No new optimization/tests/source campaign; principal/HWM10SOL retained, upgrade/staking OPEN, publicM5 NOT_READY; no Mainnet/economic change.

## Distinct N100 continuation after reviewed M283 disposition — 2026-11-01 UTC

**CONFIRMED component review; actual N runtime gates required.** M283 exact failed age predicate remains UNKNOWN; unchanged2second request/1second receive/40height policy now has failure-only fixed separate predicate capture. Public old-blockhash expiry/exact267680-byte prefix/G0 authority/protected economic state checked once; M and all prior scopes remain consumed/HOLD,90000uncertainty+370000reserve unchanged. ONE reviewed N scope283..382/max100Writes/500000fees/fixed7200seconds, no rent/funding/create, full held M evidence, fresh-original eligibility before BIND and all actual opening/admission gates mandatory. No N invocation at this publication. Exact review/source/budgets/stop conditions are at the top of [pilot state](PIV1_PILOT_STATE.md); no unchanged suite or optimization campaign. Protected principal/HWM10SOL retained, upgrade/staking OPEN, publicM5 NOT_READY; no Mainnet/economic change.

## M material freshness HOLD after41 new Writes; STOPPED — 2026-11-01 Europe/Warsaw

**CONFIRMED280Writes /556remaining**, Buffer267680candidate+530864zero;1410000confirmedfees/native286/send283. M finalized41new originals242..282, then original283 refused before native dispatch with retained sanitized `Stop: fresh_sample_aged_HOLD` at invoke_signer517. Exact request2second versus receive1second sublimit/cutoff is UNKNOWN; neither rule is relaxed. M is NONCLEAN/consumed/held, no retry or next batch.90000uncertainty/held plus370000reserve preserved with all prior originals/HOLDs. Exact original/custody/diagnostic/receipt evidence and next bounded condition are in [pilot state](PIV1_PILOT_STATE.md). No new source/test/optimization campaign. Principal/HWM10SOL retained; upgrade/realstaking OPEN, M4 OPEN_UNWAIVED/publicM5 NOT_READY; no Mainnet/economic change.

## L1 one new Write finalized; CLEAN242, continuation OPEN — 2026-11-01 Europe/Warsaw

**CONFIRMED component success, not full upload/public readiness.** New independently reviewed L original241 finalized with exact receipt/5000fee/full readback, then normal owner/worker0 and CLEAN242.239Writes confirmed/597remaining, nextoffset228484;1205000confirmedfees/native245/send242. K241 and all earlier UNKNOWN/HOLD/consumed scopes remain intact;85000uncertainty+370000reserve preserved. Sanitized diagnostics integrated without weakening D087/D088 gates; no live failure invented. Exact new original/clean proof and required NEW coherent continuation are in [pilot state](PIV1_PILOT_STATE.md). L consumed/no nextoriginal/activewriter; upgrade/staking OPEN, principal/HWM10SOL retained. M4 OPEN_UNWAIVED/publicM5 NOT_READY; no Mainnet/economic change.

## L1 new scope independently reviewed; runtime admission remains mandatory — 2026-11-01 Europe/Warsaw

**CONFIRMED exact scope GO, no new Write yet.** One distinct LoaderWrite at227528/phase241 only,1native/Ed/send/5000fee/0rent-funding-create, fixed1793549813–1793551613 then CLEAN242. Sanitized diagnostics integrated; all K191files/241original/UNKNOWN/HOLD and85000uncertainty+370000reserve preserved. Changed-path host fixture passed after one literal phase correction; unchanged diagnostics/D088/Bank/native evidence reused. Exact package/review/rights and required actual full opening/fresh state/Kexpiry/per-effect gates are in [pilot state](PIV1_PILOT_STATE.md).238Writes/598remaining; upgrade/real staking OPEN, M4 OPEN_UNWAIVED/publicM5 NOT_READY. No new RPC/sign/send at this checkpoint.

## D088 actual K progress; original241 held, upload STOPPED — 2026-10-31 UTC

**CONFIRMED six new finalized Writes after the ONE passing2second read-only qualification.** Independently reviewed K package `dc6cdad0fe5557149fd31718bed7184d12a17583bf31c3371ebeb1fe4d8cb0ff` stopped NONCLEAN at unsigned original241/`signer_attempt_unresolved`; exact underlying cause is UNKNOWN, no new send recorded. Cumulative238Writes/227528of798544candidate bytes/598remaining;1200000confirmedfees,85000uncertainty/held reservations plus370000reserve preserved. All old originals/HOLDs/consumed scopes and current K remain intact. Exact source, receipts, reviewed scopes, stop/custody facts and one bounded next condition are in [pilot state](PIV1_PILOT_STATE.md). No new qualification/live continuation/optimization campaign. **M4 OPEN_UNWAIVED; publicM5 NOT_READY; governed upgrade and real10SOLstaking OPEN; no Mainnet/economic change.**

## D088 remaining-Write freshness qualified; live K review OPEN — 2026-10-31 UTC

**CONFIRMED PROVISIONAL / TESTNET ONLY component progress, not public readiness.** Exact D088 approval limits request-start2seconds to remaining604canonicalLoaderWrites; receive-age1second/other operations1second/40heights and all custody/original/UNKNOWN gates remain. ONE newly reviewed caps0 read-only qualification passed complete final admission1.158283seconds (0.841717seconds margin), with terminal public-byte audit; no signature/send/Write/fee. Actual review SHA `af930dcc8c0d7adb289fd7e16928088e1a2a8b2b4fb4ac003e582ceabcab1f91`; full current evidence and the exact next100-Write K dependency are in [pilot state](PIV1_PILOT_STATE.md). Confirmed232Writes/604remaining;80000uncertainty+370000reserve preserved. Distinct K source/financial/authority/full-opening review remains OPEN; no current active writer/grant or old-scope renewal. **M4 OPEN_UNWAIVED; publicM5 NOT_READY; upgrade and real10SOLstaking OPEN.** Earlier dated scopes/results remain historical and unchanged.

## D087 compressed Write qualification J refused before native; material1second blocker — 2026-10-31 19:26:54 UTC

**CONFIRMED host PASS; ONE real qualification NOT_ADMITTED; execution STOPPED.** One network-DENIED host run passed9changedcases, normal0/1.034917seconds/emptyerr; [independent host/source review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/after-I-full-write-independent-actual-and-inert-builder-review.public.json), SHA302030a5da221e1e95e066a893de937720033516218f7c12821550233bd192ad. Real full zstd bytes/I import are separate from mocked freshness/native/receipt/history/stop fixtures. Existing Bank/SBF/native/SDK/Store/program evidence reused; no unchanged test rerun. Selected engine/helper/decoder and candidate/economics stayed frozen after this PASS.

ONE distinct J scope (package b25d9999651c67aa007794e3f49cc9da3aa13d6d913807ea2e76c4fb55027b7a; fixed1793474269–1793476069) allowed onlyWrite235→CLEAN236,1native/signature/send,5000fee,0rent/funding. Both SAME-original read samples correctly refused BEFORE native: RPC0.672456/0.685309seconds, complete request-start ages2.763690/2.710643seconds. Three decoder children per sample waitednormally0, summed0.030979/0.028920seconds. Approximately2seconds of other local capture/durability/dependency/current-history/source/identity work remain UNATTRIBUTED. No new native output, SEND_INTENT, signed J wire, send, receipt or finalized Write. Native238/send235/confirmedfees1170000 unchanged; nativeReserved239/feesReserved1175000. Preserve75000priorUNKNOWN PLUS5000newheldreservation (80000aggregate), separate370000reserve; no invented current on-chain fee/finality or reservation clearance.

[Independent actual J closure](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-J-stop-independent-actual-review.public.json), SHA5937944612569a0ee5b019f7adbc196bc89f466c9ab48fdc97ca5cf0d9100e5b; [inventory](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-J-stop-audited-inventory.public.json), SHAdbf5df13e5665a521eec980f34002ecff0a81933fa836663ac83d768420c7cc1:22files/3775553bytes/4WAL/fullanchor. Full35opening confirms oldELF/Squads/economic16/G0/fullBuffer; compressedG0/Buffer frames match the qualified baseline, Clock40/monotonic checks are source-bound without reviewer decoder rerun. Owner122570normal1/77.347580seconds; worker122575killed(-9) afterHOLD, normalworkerexit NOT proved; no operator signals/survivors/cleanup issues, peak314249216B/minfree10042212352B. Controlled dispatch not reached is not public non-send proof. J is NONCLEAN; once/window/rights/unsignedpacket/HOLD consumed. OldI235 original/send/HOLD/UNKNOWN unchanged, never replayed/rebound/adopted.

**Material completion condition:** isolate the measured local overhead and review ONE justified way to satisfy1second without bypassing existing safeguards; current timestamps do not isolate subfunctions. No new optimization campaign, continuation package, scope/rights, reentry, automatic retirement or replacement. Confirmed234operations/232Writes, prefix221792of798544+576752zero,604Writes remain. Upgrade/initial10SOLstaking OPEN; principal/HWM10SOL intact, M4 OPEN_UNWAIVED/publicM5 NOT_READY. **STOPPED at the material blocker; D087 remains valid, old scopes never renewed; no Mainnet.**


## D087 I stopped after one finalized Write; original235 preflight rejection remains UNKNOWN — 2026-10-31 18:08:17 UTC

**CONFIRMED independently reviewed NONCLEAN I closure/public observation.** Two changed-only qualifications passed and have independent actual reviews: [dedicated public Write component](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/loader-write-public-independent-actual-review.public.json), SHA `c5f35c150e28d2839422687c738a7b8d907db77bb9434316d2a75dd1bf92dff6` (normal0/0.782545seconds/seven cases), and [exact H entry](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/after-H-entry-independent-actual-review.public.json), SHA `415829ec93a719074ad6f42a45f71d8098aad359fb7c3b9b62a19464c1c5f349` (normal0/3.372939seconds/four cases). Both networkDENIED, no private/native/RPC/sign/send/production constructor; fixture/evidence limits remain explicit. Existing native/Store/SDK/Bank/program evidence is reused, without unchanged campaigns/global crypto replay. Pyca41.0.7 public verification is an explicitly NEW operational dependency pin, with no installation;152 existing source/cache/native/interpreter pins and exact import provenance were reviewed.

One I invocation underD087 bound package `b681cb9048d2210c123294487a5303766a57301f67a9e540429fb3cd814952ae`, source e761aae, [final readiness review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/upgrade-upload-preparation/scope-i/upgrade-readiness-review.public.json), SHA `92fc5c0122a65a4f2919cb1fc30063d1028a7a4956f1d4d8ec5d744087434599`, rights `2cc9e18af01c74c8c47fa4b381627ea7f80d27ba7635b4460325cd0c3839613b`, active owner `df1ce529554967909feaf2bb9791afce7ab5031d823750dfadeae7fa063fbbab`; fixed17:51:44–21:51:44UTC. Mandatory full opening replay passed before effects. NEW I original234 `4TjF7NCXUx8BEXFVZ6N2DLdcFaKufHerDM6AHycdE41bLwWkYdy5xyHj9NSpSnmvcc9fhcT8VmYWXiL5x9digUGo` finalized at458982932/post458982949 with5000fee/fullreadback; it is distinct from old H234, whose finality/fee/HOLD remainUNKNOWN. Total234 finalized operations/232ELFWrites/1170000confirmedfees; exact candidate prefix221792.

I235 native completed and one send transport was called. Its retained HTTP200 response is a **well-formed RPC error** `-32002`, `Transaction simulation failed: Blockhash not found`, data.err=`BlockhashNotFound`, fee:null/unitsConsumed0/logs[]; the source's generic label `RPC_missing_malformed_UNKNOWN` does not make this response malformed. Before-send sample still reported validtrue/height410399298/68heights left against lastValid410399366. Exact cause of the subsequent rejection remains UNKNOWN; this is not proved local expiry. Signed original `2FceY4ou59ydE1xMsbeHtaS4vBuDh7SnkcbN1wcXVRjNU46YX6HQXeG1ivoJgVxkNuFfiy1LihVr5kxWsqPPv2eS`, wire SHA `5edf2eba5c3d913a148ee272719a07610d15384bfb0d71704c37ce525e465c41`, remains held. Root normal owner exit1/121.040182seconds/no operator signals; worker119861 killed(-9), normal worker exit NOT proved; no survivors/cleanup issues. I is NONCLEAN, its once/window/rights/attempt/HOLD consumed. No I reentry, original resend/rebinding/adoption or automatic replacement.

[ONE public original-only observation](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/stopped-I235-public-observation-a/assessment.public.json), SHA `f6438f47f9355100cb87f9b713dc11f6a9418ff56732f69cfaf860d855af54a7`: statusNULL458985292, getTransaction id3 MALFORMED without result or error; **original235 finality/actualfee remainUNKNOWN**, new5000reservation preserved. Later finalized height410401462 and invalid original blockhash prove expiry separately. Full35union458985291 confirms BufferLoader/G0/rent4057441720/payload798544 exactly221792candidate+576752zeros; original235target is absent. G01937113920/Source259332063807; full oldELF/PD/Vault0/Squads/economic16/runtime/guardians6/4/index2 unchanged, tx3/proposal3 absent. These balances/bytes/preflight/expiry prove neither original finality/fees nor public non-send. Preserve total75000UNKNOWN (old40000+mission35000) plus370000reserve. Actual native/Ed238, actual sends235 versus234 logical finalized; never drop the extra send attempt from future budgets.

[Independent actual I closure](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-I-stop-original235-public-independent-review.public.json), SHA `71dde3c0c659c5735d931c76b9bc00a86718e1ac0df5276758e4e99a1c5a8174`, confirms only the NEW234 complete original/receipt/state/5000fee and both new234/235 public Ed25519 signatures. [Audited inventory](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-I-stop-audited-inventory.public.json), SHA `d265bd4ff7620d04ba297dbf0919d618293c51ff969c9282928662a56303b3c8`:43files/17914774bytes/9rawrecords/fullanchor; prior233facts are reused, not reaudited unchanged. Reviewer-only six-versus-actual-seven-method assertion was corrected before the review receipt, reusing the unchanged inventory; no production source or chain effect. The whole I closure is CONFIRMED NONCLEAN, not a successful upload completion.

Measured before-send request→response16.418seconds/full3571719bytes; returned Clock17:55:30UTC versus HTTPDate17:55:44/response persistence~17:55:46.744. The response-after-receive1second guard cannot itself establish how recently the provider sampled that state. The one later full35 observation took14.315seconds. These are delay/staleness facts, not proof of which bank rejected the original. **One bounded next condition:** use the completed actual I1+235 review/inventory and assess ONE genuinely Write-specific gate: FULL G0/Buffer/Clock, exact payload/rent/authority/fee/lifetime/current/original/CPI/UNKNOWN controls; omit unrelated PIV/Squads/Source reads and zero-rent operation quotes ONLY after exact compiled three-account/no-CPI conservation proof and independent scope review. Full35scope baseline and fresh pre-handover/upgrade checks stay required. No header-only Buffer, assumed payload, weaker lifetime oracle, new implementation/qualification/right or claimed speed follows from this proposal. Freshness across delayed provider replies needs an explicit safe design. A possible future new original235 would require separate exact manual D087 disposition and explicitly counted850native/853Ed/847actual-sends,612remaining operations/615Ed/newfee4795000/rent6502400/funding0/create0; these are PROPOSED, not rights or renewal of old I849/852/846. No further automatic retirements. **Execution STOPPED;235original-only recovery/technical assessment active. No governed upgrade/stake; principal/HWM10SOL intact. M4 OPEN_UNWAIVED/publicM5 NOT_READY; no Mainnet or final economics acceptance.**


## D087 H stopped at original 234 lifetime gate; 231 total Writes confirmed — 2026-10-31 17:22:01 UTC

**CONFIRMED independent stopped-H closure/public observation; execution STOPPED.** H finalized 62 new Writes (172–233), then original234 failed `fresh_original_40heights` before the send transport. Retained latest height410388508 left19 against required40, with blockhash still valid at that sample. First before-sign sample had aged1.190628917seconds and the allowed same-original read-only resample consumed36 heights. Signed original and durable SEND_INTENT exist; no phase234 send/status/receipt sidecar. This is not a normal CLEAN checkpoint. Root observed normal owner exit1 after2038.406434seconds, no operator signals; owner killed worker(-9) following HOLD, so normal worker exit is NOT proved. Cleanup is empty and both PIDs114392/114399 are absent. H once/window/grants/rights/HOLD remain consumed and immutable.

Original234 signature `qLkash55pbkmrYQ3T7uZMuZi3cnZY2626yCqrAzgXrvRQ24L81JN5kD3HbjbaPGe1M2CqwZHb2utVFKnv4eXz76`, wire SHA `ad7688fc6335c3eec27b887d6ff6e20218e3ed16a306e37e9d0967a9b0830be6`, lastValid410388527. [ONE public read-only observation](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/stopped-H234-public-observation-a/assessment.public.json), SHA `4e504ca8bd4b022164a991a6aa2123d657f918dd18b746bd9968defa3bf2a88c`: statusNULL at458973069; transaction reply MALFORMED without result or error. **Finality and actual fees remain UNKNOWN.** Later finalized height410389485 and invalid blockhash establish expiry, independently of that missing receipt. Matching Buffer and balances establish neither finality, fees nor a public proof of non-send. Retain new5000 reservation: total UNKNOWN70000 (historical40000 plus mission30000), separate370000reserve; no uncertainty clearance or old-original retry/rebinding/resend/adoption.

Full public union at458973068 confirms BufferLoader/G0/rent4057441720, exact798544payload=220836candidate bytes+577708zero; oldProgram/fullPDoldELF/Vault0slot458605256/fullSquadsPD/economic16/runtime/otherroles unchanged, sixguardians4of6/index2 and tx3/proposal3 absent. G01937118920/Source259332063807. Mission233 finalized operations/231Writes/1165000confirmedfees/native236/sends233; current original234 is separate. Principal/HWM10SOL unchanged; no upgrade or staking. [Independent actual H closure](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-H-stop-original234-public-independent-review.public.json), SHA `955bf11868986c8d3f6f53229e7aa0495cdc51efcc1d0779df4fa04362d3e498`, verifies all62 new finalized original/native/status/receipt/fullfinancial/state checks and63 public Ed25519 signatures including separate signed234. [Audited inventory](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-H-stop-audited-inventory.public.json), SHA `7170ee36ec5890f2a31dcfba21ca5124d3c246e16be54bf4b3e9eec01a4eed2e`:1508files/676967013bytes/253rawWALrecords/fullanchor with stable end identities. All171 prior facts are reused without unchanged body/crypto repetition. A reviewer-only temporary input omitted its files map; a later command had a syntax error before execution. Those procedure failures were corrected without changing production/runtime evidence or reexecuting chain actions.

Measured H202–204 cycles were30.3–31.2seconds, recorded read-only HTTP windows about7.1seconds, one status request each. A12-second sample used10.65workerCPU seconds and2.08GBcached reads with no additional physical disk reads; exact remaining sub-function attribution is UNKNOWN. H234 original-response→before-send-response30.413seconds exceeded the~25.5-second usable110-height budget in that sample. The pinned stock CLI assessment remains NO-GO for exact original/durable-at-most-once/1second/40height/receipt controls; it is reused, not rebuilt or retested.

**One bounded next completion condition:** prepare and independently qualify/review a dedicated Write operation component that binds ONLY the existing canonical template's32blockhash bytes and verifies the exact returned signed wire with existing pinned Python public Ed25519 verification, removing Write-only SDK BIND/VERIFY roundtrips. Existing native signing infrastructure, actual effect-boundary source/dynamic/full-account/fee/lifetime/current-raw/original/confirmation/terminal/HOLD controls remain required; authority/governance SDK path stays unchanged. No proven speed or new live right exists yet. [Exact manual H234 technical disposition](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/manual-H234-expired-Write-disposition.public.json), SHA `e372d6c6c594ebe1a7cbfa7f8ce6dbd4f459469777bdf1220412ab7eba9fce23`, records one possible fresh distinct idempotent Write at the same offset ONLY after new qualification/fresh expiry/full Buffer/authority/zero-target/no-writer and exact independent new-scope GO. It is not a new founder decision or live grant and grants no old-original retry/resend/rebinding/adoption; oldH and original234 remain held. Oldcaps848/851/846 remain historical; the recorded new-scope proposal explicitly counts849native/852Ed/846sends, including all3 consumed extra signatures. New initial proof/package/rights remain OPEN under standingD087, with no automatic retirement rule. Remaining605Writes+authority+seven governance=613native/sends/616Ed; candidate new fee cap4805000 satisfies1165000confirmed+30000missionUNKNOWN+4805000=6000000, rent6502400/funding0/create0/furtherautomaticretirements0. No new founder transaction/window approval is required byD087. After actual upgrade, stake admission/simulation and genuine-yield lifecycle remain OPEN. **Execution STOPPED; M4 OPEN_UNWAIVED/publicM5 NOT_READY; no Mainnet or final economic acceptance.**


## D087 H active: per-original static-file correction — 2026-10-31 16:44:23 UTC

**CONFIRMED bounded live observation; whole H closure OPEN.** One H invocation is active, owner 114392 / worker 114399, literal `/usr/bin/python3 -B /home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/upgrade-upload-preparation/scope-h/execute-upgrade-upload.active.py`, fixed 16:39:05–20:39:05 UTC. Package `b26ae78896832b041ef8944d9bd8d83dd5d327e2fa14c9289e768741a3f02f14` binds source c0018ac5 (ancestor of clean published integration b508885). [Final concrete review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/upgrade-upload-preparation/scope-h/upgrade-readiness-review.public.json), SHA `7f4983b562a8fc607aa13c300612909b801b795156024d288eab185c0eae75a5`; rights `cafec1ece5505be0a587e25dcd05561ee7036744c91540a1f7233542e0fb9729`, active owner `39b91346e64c28d00d646b775a705ec62cfaf974a7448d2beb6b57bd8d772142`, intent `813e361dd395a16ae166612ce944af2ae81315e2545ed6533362409b72b63517`. [Combined G-clean/inert-H/publication review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/clean-G-H-inert-and-publication-independent-review.public.json), SHA `4465f98147d82927e0605289c9bd15d0a57107d47c22d9cc6d89ce1c0ccaaf54`.

Mandatory full G/F opening replay passed before new effects. At this observation 5 new H Writes have durable FINALIZED records through phase 176 / slot 458963468 / post-context 458963482: exact candidate prefix 166344 bytes and cumulative confirmed mission fees 880000 lamports; no launcher HOLD. This is original-journal progress, not independent whole-H closure or an upgraded-program claim. Early new-phase cycles remain approximately 27 seconds; no sustained throughput or completion-before-expiry guarantee. Existing deployed ELF, economic 16/Squads and principal/HWM 10 SOL remain unchanged.

H activates the independently qualified NEW D087 per-original static-file policy recorded immediately below: full source/Node/candidate hashes before first SDK and before FINALIZED/close, complete exact identities at every guard; separate dynamic/freshness/authority/original checks remain. Parent BOOTSTRAP and best-effort HOLD audit limitations are explicit. All current/raw/held controls, exact ten historical full bodies, native backend's four Node hashes, full semantic opening and terminal byte audit are retained. H caps 675 native/sends / 678 Ed, new fees 5120000 / rent 6502400 / funding and Buffer creates zero. Preserve all A–G consumed scopes and uncertain originals, 65000 UNKNOWN plus 370000 reserve, whole-mission 848/851/846 and no further retirements.

**One bounded next action:** observe THIS owner through full Buffer equality and the existing Squads 4-of-6 upgrade; no reinvocation or competing writer. On normal CLEAN, bind only a fresh reviewed remaining scope under D087; on HOLD, preserve the original and diagnose read-only. Single-stake qualification is reused, but actual upgrade closure/fresh pool/minout/balances/unsigned simulation remain OPEN. Functional lifecycle OPEN; M4 OPEN_UNWAIVED / public M5 NOT_READY; no Mainnet or final economic acceptance.


## D087 G clean pause: 169 total Writes; per-original static-file correction qualified — 2026-10-31 16:36 UTC

**CONFIRMED clean finalized-only checkpoint; execution STOPPED.** G finalized 46 new Writes (phases 126–171), honored the owned stop-after-current flag and exited normally: owner 111380 / worker 111385, code 0, no signal, kill, survivors or cleanup issues. [Independent actual G closure](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-G-clean-stop-independent-actual-review.public.json), SHA `da7fb40eee60e09acf1fc51d27b800a2c1ec47140940ee99a99a3e2cf6904a9f`, verifies 46 new original signatures/messages/native bindings/statuses/receipts/financial vectors/full Buffer/economic accounts: 1105 files / 494296571 bytes / 185 raw records. [Audited inventory](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-G-clean-audited-inventory.public.json), SHA `5e8f735c6487c81ea55f52e5ef688c32c491452eb4afcb7a9aa9ee8bad3c5c95`, permits preparation reuse; successor opening still performs mandatory full hash/crypto/semantic replay. Earlier 125 finalized facts are reused verbatim without unchanged audit repetition.

Clean checkpoint SHA `54c11f7b84b052988dc57d6e0c96941c1200f5c1046c240ebc41dbdbf913986d`: next phase 172, no next original, 171 total finalized operations / 169 ELF Writes; exact Buffer candidate prefix 161564 bytes and 636980 zero tail, Loader/G0 authority/rent 4057441720. Last original slot 458959253 / post-context 458959267; old deployed ELF, economic 16 and Squads unchanged. Readback G0 1937428920 / Source 259332063807 lamports; mission confirmed fees 855000, actual native/Ed slots 173, sends 171. Root wait elapsed 1605.713405 seconds; owner peak RSS+swap 567713792 bytes / minimum free 10759528448. G once/window/rights are consumed; C30/E91 originals and all earlier HOLDs remain immutable, with 65000 UNKNOWN plus separate 370000 reserve.

The disjoint H source has passed ONE focused qualification and independent actual review. [Static-file qualification review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/per-original-static-independent-actual-review.public.json), SHA `ab784544551ff7766936860b73559c5e439a4690f1816841b74cc8d336847ee5`: normal 0 / 2.646333 seconds, network DENIED, peak 46891008 bytes. Eight real-file/lifecycle/identity/race/fixed-history/terminal/HOLD/policy cases passed, using a fixture Node file; no Node process, constructor, private signing, RPC, send or actual freshness/throughput was proved. Unchanged candidate/Bank/native/backend/SDK/Store qualifications are reused.

NEW explicit D087 Testnet-only policy `NEW_D087_PER_ORIGINAL_STATIC_FILES_FULL_BEFORE_SDK_AND_FINALIZED` covers ONLY exact source/Node/candidate static files. Full hashes precede first SDK of each original and FINALIZED/close; complete dev/ino/uid/gid/mode/nlink/size/ns-mtime/ns-ctime identities are checked at every guard and immediate SDK/native/send boundary. Identity failure latches HOLD, without resealing changed/restored files. File proof binds exact package/scope/phase/static pins and certifies no authority, original lifetime or freshness. All dynamic/current/raw/anchor/held checks, native backend's four Node hashes, ten full historical-body boundaries, private finalized-sidecar proof and full terminal byte audit remain. Parent view performs first full static audit then complete identities; successful worker forces terminal full audit. HOLD attempts a best-effort full static diagnostic; constructor/control/kernel/resource failures need not complete it. No inherited consumed Node exception or Mainnet acceptance. Source removes nominally 1952814285 static bytes read per ordinary Write; this arithmetic is not a live speed guarantee.

One fresh read-only pool observation at finalized context 458960807 / epoch 1075 confirms pool/mint owners/layout/supply, zero SOL deposit fee and no deposit authority: 10b lamports still mint 7454439468 units, conservatively worth 9999999999, real loss exactly 1 lamport. Native minimum delegation is 1 SOL. [Current arithmetic assessment](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/lifecycle-pool-before-upgrade-readonly-b/arithmetic-assessment.public.json), SHA `be6508b5c986b936dd88cda4b91c0ed7ef3cb384d9b19d2e91d1a74a750d7f85`. This supports the candidate predicate now, not future stake admission, public simulation or actual upgrade.

**One bounded next completion condition:** independently review and bind ONE new H continuation from genuine G CLEAN, source c0018ac5 (ancestor of subsequent documentation-only publication), then observe it through complete Buffer equality and existing Squads 4-of-6 upgrade. Remaining 667 Writes + authority + seven governance operations = 675 native/sends / 678 Ed slots, new fees 5120000 / rent 6502400 / funding and Buffer creation zero. Mission 855000 confirmed + 25000 mission UNKNOWN + 5120000 remaining = 6000000; mission caps 848/851/846, retired actual native/Ed 2, further retirements 0. H actual window/grants/rights/once remain OPEN/inert here. No G reentry or uncertain original replacement. Prepared stake still requires actual governed upgrade closure, fresh pool/minout/balances and independently reviewed unsigned simulation. Principal/HWM remain 10 SOL; functional lifecycle OPEN, M4 OPEN_UNWAIVED, public M5 NOT_READY; no Mainnet or final economic acceptance.


## D087 G active: clean F continuation and corrected owner monitor — 2026-10-31 16:16:59 UTC

**CONFIRMED bounded live observation; whole G closure OPEN.** One G invocation is active (owner 111380 / worker 111385), exact literal `/usr/bin/python3 -B /home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/upgrade-upload-preparation/scope-g/execute-upgrade-upload.active.py`, fixed 15:59:51–19:59:51 UTC. Package `d86c26f519190480d76ccaef601efafa2a6d5ac385e6933d863454f2886c5a0e` binds source `6179fcfd9fc02efe7a7b310ba5f79f50270d4896` (verified ancestor of clean published integration HEAD). [Concrete final G review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/upgrade-upload-preparation/scope-g/upgrade-readiness-review.public.json), SHA `da31d24800fd31ec00925310aed829bee2b1d2d0c4c1486559c2abee2bfd1cd9`; rights `74b74e3cd6c3cf2ae86b7df08ec161300d6746ce8bece1db8ef95a631e40e929`, active owner `38550f05422452b344dc9b9be1a614458fa2581caeddaf789dc3803a6bd19d53`. [Combined clean-F/inert-G/publication review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/clean-F-G-inert-and-publication-independent-review.public.json), SHA `04f9ebd179f1b9d715e0bd1b31a10016a5f9afa27a2b5598bfce9f96988f3cb6`.

Mandatory opening import of the genuine F CLEAN checkpoint passed before new operations. At this observation 26 new G Writes have durable FINALIZED records through phase 151 / slot 458956002: candidate prefix 142444 bytes, cumulative mission fees 755000 lamports, no launcher HOLD. This is journal progress, not a whole-scope independent closure, upgraded-program claim or sustained-throughput guarantee. G changes only the qualified owner memory monitor (one `/proc` pass over the same complete retained group union); worker engine/helper/Store/signing/receipt/security gates remain unchanged. Actual monitor CPU cost is lower, while transaction cycles remain slow; no isolated throughput saving is claimed.

G caps 721 native/sends / 724 Ed25519 slots, 5,350,000 fee lamports, 6,502,400 rent, funding/create zero. Preserve 65,000 UNKNOWN plus 370,000 reserve, retired actual native/Ed slots 2 and whole mission caps 848/851/846; further automatic retirements zero. All A–F once/windows/rights/holds and C30/E91 originals remain immutable and consumed. G retains full semantic opening replay, private authenticated finalized-sidecar identities, full current/raw/anchor/control/unknown checks, exact ten historical-body boundaries, full terminal byte audit, original one-second/40-height gates and original-only UNKNOWN/HOLD recovery. No staking during upload; existing 10 SOL principal/HWM/economics unchanged.

**One bounded next action:** observe THIS owner through full Buffer equality and the existing Squads 4-of-6 upgrade; never reinvoke G or start a competing writer. On genuine CLEAN pause, bind a distinct independently reviewed continuation; on HOLD, preserve the original and diagnose read-only. A disjoint prepared correction is under review for a future scope: private per-original proof of ONLY source/Node/candidate static files, full hashes before first SDK and at closure/HOLD/terminal, complete identities at every guard, with dynamic/current/raw/held checks and exact ten historical-body boundaries unchanged. It is PROPOSED/OPEN, not active G policy; no old Node exception is renewed. Existing single-stake host qualification is retained, but actual upgrade closure/fresh pool/minout/public simulation and final stake binding remain OPEN. **Functional lifecycle OPEN; M4 OPEN_UNWAIVED; public M5 NOT_READY; no Mainnet or final economic acceptance.**

## D087 F clean pause: 123 total Writes; owner monitor correction qualified — 2026-10-31 15:49 UTC

**CONFIRMED clean finalized-only checkpoint; execution STOPPED.** F finalized 35 new original Writes (phases 91–125), then honored the exact owned stop-after-current flag. [Independent actual F closure](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-F-clean-stop-independent-actual-review.public.json), SHA `71ea4eaea76b9be92e2680b294fcaa20c1033a0ab7f1bfcd966e6d930a393af7`, verifies all 35 new signatures/messages/native bindings/statuses/receipts/financial vectors/full Buffer/economic accounts, 844 securely hashed files and 141 raw records. [Audited inventory](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-F-clean-audited-inventory.public.json), SHA `b0d0b444d0e320e7487025cf5b65907b23d9b0f11c41cbc1ff0c905538e23e13`, preserves that audit for preparation; a successor still performs its full mandatory opening replay. Earlier B–E source-bound evidence was reused without repeating its body/crypto audit.

Exact clean checkpoint SHA `102db4fc63045129cf5c7d676705b467133d293e8e34bdc073e9db954c0938c0`: next phase 126, no next original, 125 total finalized operations / 123 ELF Writes, 117,588 candidate bytes plus 680,956 zero tail. Last finalized slot 458948340 / post-context 458948353; Buffer Loader/G0/rent 4,057,441,720, old deployed ELF, economic 16 and Squads unchanged. At that readback G0 was 1,937,658,920 and Source 259,332,063,807 lamports. Mission fees 625,000; actual native/Ed slots 127, sends 125. Owner 109328 and worker 109334 exited normally with code 0, no signal/kill/survivors/cleanup issues; peak RSS+swap 565,817,344 bytes and minimum free 11,270,217,728. F once/window/rights are consumed; no F reentry. E91 and all prior holds remain unchanged, with 65,000 UNKNOWN plus 370,000 reserve.

One demonstrated owner-only defect is corrected for a NEW scope: retained historical process groups caused one complete `/proc` scan per group at each memory sample. The new helper scans once for the same complete retained group union plus owner, with identical RSS+swap parsing, exit/error handling, cap, cadence and cleanup. [Independent actual focused qualification](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/owner-single-proc-independent-actual-review.public.json), SHA `966502a57068482dfab9566aed517e8ee61fb8c39cd625faab28a02b7a9bbb5e`, binds the single normal 0.26037-second network-DENIED run. Deterministic reference-equivalence fixtures prove the implementation change, not live savings or an atomic memory snapshot. Worker engine, finalized-sidecar proof, fresh one-second/40-height gates, native/send/original/receipt oracles are unchanged. This is a bounded implementation correction under D087, with no new policy exception or founder decision.

The disjoint future single-stake executor also passed ONE changed-control host qualification (normal 0.818 seconds/network DENIED). [Independent actual review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/post-upgrade-stake-preparation/single-stake-changed-b-independent-actual-review.public.json), SHA `f0d6f221e223dbf21f5a222dbc515f3cf1ae25d8a6b1897129cd71705c14acad`. Five synthetic financial/CPI/simulation/identity/original-HOLD cases passed; no actual constructor/owner/Node/private/RPC/signature/send, public simulation or live one-second feasibility was proved. Stake remains inert. The 65,000 UNKNOWN plus any future uncertainty are additive, with the separate 370,000 reserve preserved.

**Next bounded completion condition:** independently bind and launch ONE distinct remaining-only G scope using the actual F clean checkpoint and corrected owner. Remaining 713 Writes + authority + seven Squads operations = 721 native/sends / 724 Ed25519 slots; new fee cap 5,350,000 and rent 6,502,400, funding/create zero. Mission bound: 625,000 confirmed + 25,000 mission uncertainty + 5,350,000 remaining = 6,000,000; whole caps 848 native / 851 Ed25519 / 846 sends, further retirements zero. Preserve exact candidate/identities, full private opening replay and terminal byte audit, all current/raw/control/HOLD protections. G time/grants/rights/once and actual governed upgrade remain OPEN at this checkpoint. After actual upgrade: bounded exact final original/ProgramData closure, fresh pool/minout/balances and independently reviewed unsigned simulation before the prepared one-stake operation. Principal/HWM remain 10 SOL; functional lifecycle OPEN, M4 OPEN_UNWAIVED, public M5 NOT_READY; no Mainnet or final economic acceptance.

## D087 F active: qualified finalized-sidecar scope proof — 2026-10-31 15:32:35 UTC

**CONFIRMED bounded live observation; full scope closure OPEN.** One corrected combined qualification passed normally in 19.887 seconds, network DENIED, empty stderr, peak 248,979,456 bytes. Actual 92 public Ed25519 checks and 90 retained original receipt facts passed; local Store promotion/terminal/corruption and zero-new-CLEAN dispatch cases are explicitly fixtures. Earlier failed qualifications are preserved: projection/full-fact representation mismatch, then six inherited non-sidecar controls correctly rejected by the strict finalized-only partition. The exact immutable seed now retains 53 verbatim FINALIZED rows plus the original review projection; those six controls are FULL checked on every guard. No production oracle or eligibility filter was weakened, and no unchanged program/Bank/SBF/CLI suite was rerun.

[Actual qualification and inert source/owner/package review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/scope-finalized-F-combined-actual-inert-independent-review.public.json), SHA `b018bc2adcf1824d5aabe6ab1af0c8d5f5c5e513cb707c86945b2e92c1c4dd85`. New F package `91bb9cf954c5d7ee208f3c431ed7bf5d4ee01fac60db10604dd9a1f1f4f895ca` binds source `2c692a5f7fae0800c836de800229320a76a687ac`, exact candidate and existing identities; [concrete final review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/upgrade-upload-preparation/scope-f/upgrade-readiness-review.public.json), SHA `c5bf1fa697d449f8225f4264848e73dea754e9fa34f955c7c23c35786445b1a8`. Rights SHA `03776eac766244e8639c4fe355b740c5c32d5d3198b8c99e7bc6c5eb9226f374`; active owner SHA `b9af12e9c0bdc75d30a6fadb6a80db73013a75093da41efe4fa81b51c28e8515`. Fixed window 15:26:49–19:26:49 UTC, one literal `/usr/bin/python3 -B /home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/upgrade-upload-preparation/scope-f/execute-upgrade-upload.active.py` invocation, owner 109328 / worker 109334. At this observation: 4 new FINALIZED Writes through phase 94, exact candidate prefix 87952 bytes and cumulative mission fees 470000 lamports; no launcher HOLD. This is an active observation, not an independent whole-scope closure or a sustained-speed claim.

New explicit D087 policy: full semantic/crypto receipt replay and hashes at scope opening; private scope-lifetime proof covers ONLY authenticated FINALIZED phase sidecars. Every guard checks complete file identities/inventory; current/unfinalized sidecars, all raw WAL/anchors and controls remain FULL byte-checked. Current promotion requires exact own-original receipt/state, durable FINALIZED and matching owner accounting. Exactly ten source-bound historical RPC bodies retain full audits at original/native/send/success/close boundaries with complete identities between them. Full terminal byte/identity audit of the already authenticated evidence precedes one-use matching CLEAN/RESULT exposure; no subsequent effect can reuse a terminal proof. This clarifies earlier terminal 'replay' wording: semantic receipt verification is performed at opening/current closure, without repeating unchanged terminal crypto. No persisted/global/caller proof or inherited D075 exception. Fresh one-second/40-height gates, exact original custody and UNKNOWN/HOLD remain.

F caps 756 native/sends / 759 Ed25519 slots, 5,525,000 new fee lamports and 6,502,400 rent; funding/create zero. Preserve 65,000 UNKNOWN plus 370,000 reserve, all C30/E91 signed originals, D38 unsigned packet, every prior once/window/HOLD. Mission caps remain 848 native / 851 Ed25519 / 846 sends, further automatic retirements zero. An authenticated owned stop-after-current request is read only between finalized originals and can produce a clean checkpoint; it grants no restart or replacement.

**Next bounded action:** observe THIS owner through complete Buffer equality and the existing Squads 4-of-6 upgrade; never reinvoke F or start another writer. On clean pause, independently bind one distinct remaining-only continuation. On HOLD, preserve and diagnose original-only. Prepare the disjoint single-stake package while F runs; actual fresh upgraded ProgramData, final original receipt/closure, pool/minout and unsigned public simulation remain OPEN. Principal/HWM remain 10 SOL; genuine yield, withdrawal minimum/cooldown and later lifecycle conditions are not fabricated. **Functional lifecycle OPEN; M4 OPEN_UNWAIVED; public M5 NOT_READY; no Mainnet or final economic acceptance.**

## D087 E stopped: 88 total Writes; original 91 expired — 2026-10-31 15:00 UTC

**CONFIRMED upload progress; execution STOPPED.** E finalized 53 new Writes (phases 38–90). The mission now has 90 finalized operations, 88 ELF Writes, an exact 84,128-byte candidate prefix and 714,416-byte zero tail. Confirmed mission fees are 450,000 lamports. [Independent actual E closure](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/remaining-E-stop-original91-public-independent-review.public.json), SHA `161a5bf9defe6de4c53787cdebc6138291c381a94f7d65fd34da15f7972bef93`, verifies the 54 new signatures, 53 exact finalized receipts/readbacks and 217-record chain. The separately retained audited inventory SHA is `0ed9a5a07d5ec32a5ab6a7461b79cfdcf2379f50e6330b20bbcef4a042218c7e`; preparation may reuse that audit, but a new scope must perform its full private opening replay.

Original 91 (`4aEbiioDvZkfPxpHrdxE2BPLRbLKfCH46SgAox4XBE4YFto3rWTfUdsbD4e8Ab1hyWx68vTzfjV2747Nu2Qt4NHo`, wire SHA `6599ec491f47b94b63903987d981f33ba94fef617e3b1265549f9689ad3ce0ce`) was signed and durably recorded. Its before-send gate refused transport: height 410348475 exceeded last-valid 410348471 and blockhash validity was false. No phase-91 send sidecars exist. Owner 105603 and worker 105609 exited normally with code 1; no operator signal, kill, cleanup issue or survivor. E is NON-CLEAN: preserve its original, once, fixed window, HOLD and reservation unchanged; do not reinvoke E.

The one subsequent public observation at account context 458932192 / finalized height 410349481 confirms the same Buffer, Loader owner, G0 authority, rent 4,057,441,720 and exact prefix/zero tail. Other accounts except G0/Buffer/Clock are unchanged, including the 16 economic accounts, old deployed ELF, Squads and absent transaction/proposal 3. G0 is 1,937,833,920 lamports and Source 259,332,063,807. Original status is null; its transaction response contains neither result nor error and remains MALFORMED/UNKNOWN. Matching bytes and expiry do not prove original finality or fees. Preserve 65,000 total UNKNOWN lamports and the separate 370,000 historical reserve.

[Exact E91 manual policy under standing D087](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/manual-E91-expired-Write-disposition.public.json), SHA `9ce59602ad7798982c472d5e577ae4d3986e14ebed702031c0eaddb4ed7c925e`, permits only one distinct independently reviewed remaining scope, after fresh expiry/same-Buffer/prefix-zero/no-writer checks. It grants no live rights, renews no old scope and never reuses or resends the expired signature. Remaining: 748 Writes plus authority and seven Squads operations = 756 sends/native calls and 759 Ed25519 slots; new fee cap 5,525,000, rent cap 6,502,400, funding/create zero. Cumulative actual caps are 848 native / 851 Ed25519 / 846 sends; two historical extra signed originals remain consumed. Further automatic retirements: zero. Mission fee bound: 450,000 confirmed + 25,000 mission uncertainty + 5,525,000 remaining = 6,000,000 lamports.

**Next bounded completion condition:** remove the demonstrated repeated full-finalized-sidecar scans with one coherent, independently reviewed D087 scope-private proof. Full replay/hash at opening and terminal closure; complete immutable file identities at every guard; current phase, raw WAL, anchors, controls and nonfinalized evidence remain fully byte-checked. Eligibility must derive from exact durable finalized receipts, never caller input. This is a new explicit policy review, not an inherited D075 exception. Changed-source review and one combined targeted qualification remain OPEN before new rights or invocation. Reuse unchanged candidate/Bank/CLI evidence; no generic launcher rebuild. Continue through full Buffer equality and the existing Squads 4-of-6 upgrade, then fresh reviewed real staking. Principal/HWM remain 10 SOL. **Functional lifecycle OPEN; M4 OPEN_UNWAIVED; public M5 NOT_READY; no Mainnet or final economic acceptance.**

## D087 E active at 2026-10-31 14:13:04 UTC

**CONFIRMED bounded live observation / full closure OPEN.** One qualified/reviewed scope E is running once (owner105603/worker105609), package3222117a…11eedef, fixed14:06:49–18:06:49UTC. At observation:9 new originals finalized, prefix42064bytes, cumulative230000lamports fees; no HOLD/terminal. New full-hash-before-fresh/unchanged-file-identity admission and max2 read-only samples for the SAME original preserve exact1s40/durable original/UNKNOWN; no transaction replacement. Caps809sends/812Ed/5795000newfee/6502400rent/funding0/create0;60000UNKNOWN/370000reserve and all old scopes preserved. [Current pilot checkpoint](PIV1_PILOT_STATE.md). Verify actual owner/records before any action; do not reinvoke E or create another writer. Buffer completion/governed upgrade/stake/lifecycle OPEN; M4 OPEN_UNWAIVED/public M5 NOT_READY.

## D087 D: eight more Writes finalized; unsigned38 expired/HOLD — 2026-10-31 UTC

**CONFIRMED**35 total Writes/33460 candidate bytes,37 finalized operations/185000lamports fees. Scope D stopped before phase38 native/signature at the1second sample-age gate. Normal worker/owner exits1, no survivors; unsigned packet expired. Preserve every D once/window/HOLD and5000UNKNOWN: total60000UNKNOWN +370000reserve. Fresh full35 verifies exact Buffer/authority/rent, unchanged economic16/oldELF/Squads and principal/HWM10b. Distinct reviewed remaining scope under D087:809sends/812Ed/5795000newfee/6502400rent/funding0/create0; no automatic replacement. Next is one coherent sample-age correction with full static/dynamic integrity and unchanged1s40, followed by exact new scope review. [Current pilot checkpoint](PIV1_PILOT_STATE.md#d087-d-stopped-after-eight-more-writes-unsigned38-expired--2026-10-31-utc). Execution STOPPED; functional lifecycle OPEN; M4 OPEN_UNWAIVED/public M5 NOT_READY.

## D087 C:27 Writes finalized, signed original30 expired/HOLD — 2026-10-31 UTC

**CONFIRMED**25812candidate bytes/27Writes and135000actualWrite fees; B+C145000confirmedfees. Fresh exactBuffer/economic16/olddeployedcode remain verified. **UNKNOWN** signedoriginal30 finality/fees: statusnull and malformedreceipt;5000reserved, total55000UNKNOWN+370000reserve preserved. C is consumed/HOLD/non-clean. D087 permits the exact manually reviewed expired idempotentWrite disposition in a distinct scope, without oldsignature reuse or automaticretirement. Remaining817sends/820Ed/5840000newfees/6502400rent/funding0/create0; cumulative847native/850Ed explicitly includes C30's consumed signature. Next: ONE source-qualified/reviewed exact held-C entry plus static audits at actual execution/effect boundaries; all dynamic/current/nonfinalized checks and1s40 remain. See [current pilot checkpoint](PIV1_PILOT_STATE.md#d087-c-stopped-after-27-writes-exact-expired-original-disposition-reviewed--2026-10-31-utc). Execution STOPPED; preparation active underD087, M4 OPEN_UNWAIVED/public M5 NOT_READY.

## D087 B: two finalized, first Write held before signing — 2026-10-31 UTC

**CONFIRMED** Source5SOL funding and existing Buffer creation,10000lamports actual fees; principal/HWM10b, all16 economic accounts and deployed code unchanged. Fresh public Buffer readback is exact798581bytes/G0authority/all-zero798544payload. **OPEN** remaining836Writes and governed upgrade: firstWrite failed1second admission before native/signature/send, and B is consumed/HOLD with separate5000UNKNOWN, not a clean continuation. A5000UNKNOWN and older40000UNKNOWN/370000reserve remain preserved. Actual execution STOPPED; assess/review one simpler single-query remaining-only scope using this Buffer, with no newSourcefunding/create or repeated founder approval underD087. See the [current pilot checkpoint](PIV1_PILOT_STATE.md#d087-upgrade-b-stopped-after-finalized-funding-and-buffer-creation--2026-10-31-utc) for actual original/receipt/exit/public-state evidence and next bounded condition. PROVISIONAL Testnet-only correction; M4 OPEN_UNWAIVED/public M5 NOT_READY.

## D087 upgrade scope A consumed before signing; RPC admission correction OPEN — 2026-10-31 UTC

**CONFIRMED actual stop / no new upgrade.** Candidate code remains qualified and published at `d0e5058`; its SBF/Bank/targeted evidence is reused. The corrected dedicated host qualification passed with explicit mock signer/chain limits ([actual review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/dedicated-upgrade-actual-host-independent-review.public.json), SHA `5b9587385e87e463767f221934f045b63f178dbd77b0b42d7d4ecfa559086582`). One independently reviewed live scope A was invoked once, with a fixed 11:33:48–15:33:48 UTC window. Its initial original query succeeded, but the eleven-method before-sign batch returned HTTP429. Durable records stop at SCOPE/PREPARED/SIGN_ATTEMPT/HOLD: native calls0, sends0, one all-zero unsigned signature slot, no Source attempt directory, signed wire or SEND_INTENT. Existing signer-profile metadata was read; private-key signing branches were not reached. The root observed parent normal exit1; the owner killed its worker (-9), so normal worker exit is not proven. No funding, Buffer creation/upload, upgrade or staking occurred in this scope. [Actual stopped-scope review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/dedicated-upgrade-live-a-stopped-independent-review.public.json), SHA `16ee9d0ad4d23c96e566e0f52b506d58fb0c25c58fc8dbbae8870714218d08b9`.

A's once, original, expiry, HOLD and **separate5000-lamport reservation / original-fee UNKNOWN** remain immutable. It is not a clean continuation and is never rerun. Old40000 UNKNOWN and370000 reserve remain separate. Later finalized public height410300558 exceeds A's unsigned original last-valid410297763; this expiry and the observed Buffer absence are not a transaction-finality or fee receipt.

The later public35 observation at458882123 confirms the new Buffer/transaction3/proposal3 remain absent and all30 other non-Clock accounts, including PIV economic16, existing ELF and Squads, are unchanged. **Source alone received an unexplained10000000000-lamport increase**, reaching264332068807; origin remains UNKNOWN and is not PIV contribution, principal or yield. The next exact scope must protect this entire credit and A's5000 reservation, with Source floor259000005000 and unchanged5b operational funding; it must not rely on the unexplained credit to enlarge spending. [Public follow-up](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/upgrade-one-account-call-public-admission-a/stopped-a-public-state-followup.public.json), SHA `2c81edcb81638961013768469416d41e09512a87c9732adfb78d750d3c5f9928`.

**One bounded next completion condition:** qualify the smallest dedicated one-account-call-per-batch correction, then independently bind a distinct new D087 scope B. Public probes confirm exact full-union batch8 and header singleton1 are admitted; duplicate-account batches were rejected, without proving a numeric provider limit. Full boundaries use one full-union read; normal boundaries use two fixed read-only leaves with complete raw capture and freshness measured from the earliest response. Keep all exact accounts/headers/full bytes, fees,1second/40-height/original/HOLD gates, finite resources and original-only custody. Reuse unchanged program/Bank/previous host checks; no generic launcher rebuild or new founder transaction/window approval. New source qualification, exact fresh balances, namespace, technical window, grants, review and rights remain OPEN. **Existing deployment remains confirmed; governed candidate upgrade and functional lifecycle OPEN; M4 OPEN_UNWAIVED / public M5 NOT_READY.**


## D087 PROVISIONAL initial-rounding candidate qualified; governed execution OPEN — 2026-10-31 Europe/Warsaw

**CONFIRMED source-specific local qualification / PROVISIONAL TESTNET_ONLY rule; no new live effects.** The smallest default-off native experiment admits exactlyone real quantization-loss lamport for the pristine existing10SOL conversion at actualinitialsequence0. Recordedprincipal/HWM/contribution stay10000000000, floor-valued assets9999999999; recovery up toHWM is not yield. Strict default/legacy and othernative identities/amounts/history/losses remain rejected; all earlier account/authority/zero-fee/output/custody/checked-arithmetic/CPI gates remain. No schema, migration-reserve, recipient/split or Mainnet acceptance change. See the explicitly PROVISIONAL note above the unchanged accepted master-specification body.

[Independent final candidate qualification](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/initial-rounding-candidate-actual-independent-review.public.json), SHA`9b06a76299d54ba7d276c3091d9dac3ad42e203998809a606fb797eb49a68105`, verifies all143 frozen inputs, targeted nativeHOST featureON/OFF two newtests each, one unchanged strictnative/one purelegacy case reused, two targetedCLI pin/disclosure checks, ONEsource-specific SBF compilation/standardstrip and corrected captured-state realBank runtime. Selected `/tmp/piv1-bank-smoke-initial-rounding-sbf-20261031-a/artifacts/piv1.stripped.so` is798544B/SHA`beb0bd71e0b675355b2f6f584436a587f6e332c02da5fbc39d04a0092fcc1819`; raw893280B/SHA`928c6e6743e93c08be6b5576732da52da09cfc53a24e11792870b56e6e638756` preserved. Every allocated section/programheader/loadedbyte/entrypoint/dynamic symbol/relocation is equivalent; no ExtendProgram is needed for existing892352capacity. Post-upgradePD must be candidate798544+93808zero padding, fullaccountlength892397 and unchangedauthority, not a truncatedaccount or an ignoredtail.

[Actual captured-state Bank report](/tmp/piv1-bank-smoke-initial-rounding-bank-run-20261031-b/result.json), SHA`698e48c44f4d41485435217ea3c8752dc2c1c1dfda3e01d419990990c27b944b`, completedwait0/5.672238s/62967808Bpeak/12830580736Bminfree/networkDENIED/emptyerr. ExactselectedPIV+pinnedrealToken8/pool2.0.3 executed10b→7454474789units, actualbook9999999999/cost1/HWMcontribution10b/grossyield0. Exact protectedCPI/Systemtransfer/TokenMint/event, all71accountmaps across7snapshots/497rows, lateouterrollback, identicalreplay/noextrafee and second-conversion rejection pass. Success933008CU requires the tested1.4mCU/262144heap envelope, not a default200k assumption. **Evidence is unsigned localBank4.2 with syntheticClock/rent/capabilities/feePayer/ELFloading; no liveSignercontrol/public4.4equivalence/upgrade/finality/chainfees or yield claim.**

Allactualfailures preserved: rejectedsequence1 prototype; missinggeneratedCargooutput build101; reviewedreversible28producer/56renamecachequarantine withno deletions andoneunchangedbuildretry; firstzeroCU Bank profile caused by a newtestreferencingunloadedlegacyPROGRAM. The fixture-only correction and diagnostic retainstrictasserts; no diagnostic-onlyfailure rerun, no repeatedSBF/unchangedsuite. FinalBanksourcefreeze SHA`fd6197efdc3a047657d3016541b5fd8c14ed8549bdf4890d50007b7dc2afeb65`; all142otherinputs/candidate unchanged.

**Next single bounded completion condition:** independently qualify and bind the dedicated newD087836-Write Buffer+existingSquads4-of-6 upgrade mission, using currentstate/exactnewartifact and pure original-custody primitives, excluding obsolete consumed3GBancestry controllers. Operationalfunding/rent/fees must stay external to the existing10SOL principal, with verifiedwallets/finite technicalbounds, fresh1s40 native-admission/before-send gates, exactoriginals/receipts/fullBufferreadback/PDprefix+zerotail/PIVeconomic/governance preservation and UNKNOWN/HOLD. Cleancontinuation needs exactpreviousFINALIZED-only replay and freshdistinctreviewedrights; no oldonce reentry/uncertainreceiptadoption/replacement. Afteractualgovernedupgrade, separatelybindthetestedprincipal-staking packet againstfreshprotocolstate; genuineyield/nativewithdrawalminimum/cadence/cooldown/compounding/KIF remain laterrealconditions, not simulatedcompletion. D087 needs no routinefounderapproval pertransaction/window. NO new Source/G0privateaccess/signature/funding/Buffer/write/upgrade/stake has occurred. OldA/B/945/40000UNKNOWN/370000reserve unchanged. **M4 OPEN_UNWAIVED/M5public NOT_READY; completefunctional lifecycle OPEN; Mainnet/finaleconomicacceptance separate.**


## D087 initial staking correction: HOST/SBF confirmed, captured-state Bank OPEN — 2026-10-31 Europe/Warsaw

Standing D087 is recorded/published at32b4aace8e31c3fc77d8702908794b10eacae731. The PROVISIONAL Testnet-only default-off native initial10SOL conversion permits exactlyone actual quantization-loss lamport while preserving10b principal/HWM, floorvaluation, zero fictitiousyield and all earlier account/CPI/zero-fee safeguards. Exact actual virgin sequence is0; the sequence1 prototype/fixture was rejected and retained as historical. [Changed source/corrected native HOST review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/initial-principal-rounding-changed-source-host-independent-review.public.json), SHA`e1fdd4eb6ba55a90b9837cf3ffdbb9ced82965420012953695be2f71d374e1b8`, confirms corrected featureON/OFF two new tests each; one existing strict native and one pure legacy case reused. Fresh read-only63 context458858266/epoch1074 confirms all62nonClock accounts unchanged, exact tenSOL/Piv/governance/index2/oldELF/currentpool and balances; [actual observation review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/public63-before-correction-actual-independent-review.public.json), SHA`9a25a2acd9e4b95177e489d336aef075ff1b962497b9417807fb432cf3af9c2d`. Initial maxsize-only empty RPC refusal is retained; no signing/effects occurred.

One pinned SBF build passed without compiler/stack diagnostics: preserved raw893280B/SHA`928c6e6743e93c08be6b5576732da52da09cfc53a24e11792870b56e6e638756`; selected standard stripped798544B/SHA`beb0bd71e0b675355b2f6f584436a587f6e332c02da5fbc39d04a0092fcc1819`, strictELF/allallocatedsections/programheaders/loadedbytes/dynamicentry/relocations equivalent. Candidate fits existing892352payload capacity; NO ExtendProgram. Exact finalPD expectation is candidate798544+93808zero bytes, not a shortenedPD account. Raw/derivative reports are retained in `/tmp/piv1-bank-smoke-initial-rounding-sbf-20261031-a`; frozen143inputs SHA`315506773afac1bc564061977335c1582c4fd114c36b406bd440d46327db2d7c`; two changed-source-pin/disclosure CLI tests pass.

**Current blocker/completion condition:** ONE source-specific captured-state realBank qualification. Its first build exited101 after135.54s without resource stop: stale existing Cargo build-script metadata claims a generated rustversion OUT_DIR file exists when it is absent. This is a generated-cache defect; no Bank runtime result or candidate deployment follows. Failed logs/monitor remain in `/tmp/piv1-bank-smoke-initial-rounding-bank-build-20261031-a`. One bounded reversible group cache repair is under review before the same frozen build; no perdependency retry loop, source/toolchain/dependency change or repeated SBF/unchanged suite. Dedicated new D087 upload/governed-upgrade preparation reuses pure exact-original primitives and current deployed state, excluding obsolete consumed3GB ancestry controllers; source/readiness/finitefunding/time/actualreceipts reviews remain mandatory. NO new private access/signature/funding/Buffer/write/upgrade/stake occurred. OldA/B/945/40000UNKNOWN/370000reserve unchanged. Actual execution STOPPED pending new technical qualification; authorized development continues. M4 OPEN_UNWAIVED/M5public NOT_READY; final economic acceptance/Mainnet separate.


## D087 standing Testnet lifecycle mandate — 2026-10-31 Europe/Warsaw

**CONFIRMED standing development/testing/operational authority; functional completion OPEN.** D087 records the direct founder mandate through real staking/yield accounting/delayed withdrawals/native beneficiary settlement/compounding/KIF/governance tests, including independently reviewed upgrades of the existing program through Squads4-of-6. [Direct durable approval](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-standing-testnet-approval.public.json), SHA`6c14b3976dc4c2e1df58332498929ebd375b704a5d15f6d6c1d66f5280ec18fd`; exact directive SHA`d758e53582a6da4492c5d5fa42f74c8e53e94dd0b69e47ef97dda5ddd2585db5`. No routine founder approval per Testnet transaction/signature/correction/upgrade/window: independently review new exact source/artifact/state/authority/funding/finite technical bounds and fresh-original receipts. Old scopes remain consumed; actual security checks and UNKNOWN/HOLD remain binding.

**Immediate bounded step:** diagnose and implement the smallest safe principal-staking rounding correction using existing10SOL; any economic-policy experiment is PROVISIONAL/TESTNET_ONLY, preserving recorded10b principal/HWM, conservative actual asset valuation and zero fictitious yield. Compare safe alternatives; targeted changed-behavior/source review and exact governed upgrade package before effects. Existing B11operations are finalized/consumed, not rerun; last retained63state458689277/epoch1074 is HISTORICAL until a fresh required observation. All old945uncertainty/40000UNKNOWN/370000reserve remain preserved. No new live package/signature/send/upgrade exists at this mandate checkpoint; actual execution STOPPED pending the new reviewed technical scope, while authorized development continues.

This new mandate supersedes older narrower no-upgrade/no-new-Testnet-write/founder-per-window restrictions only within D087; it supplies no Mainnet authority, final economic-policy acceptance, M4 waiver, main publication or final founder acceptance. **M4 OPEN_UNWAIVED; M5/public NOT_READY; verified functional lifecycle still OPEN.** Earlier entries retain their historical scopes.


## D083/D085/D086 actual eleven-operation B completion — 2026-10-31 UTC

**CONFIRMED actual Testnet funding/unpause/1+9/initial bootstrap; B CONSUMED_COMPLETE.** [Independent actual closure](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-b/functional-trial11-B-actual-independent-review.public.json), SHA`887fe583466a77c5d630a2becd479aafe02dae477b04343da366a8598b7ae4a8`, verifies all11 original finalized transactions/16 public Ed25519 signatures/exact compiled CPI/full63-account readbacks and bank debits. Source10b→H2, seven Squads transaction2/proposal2/four-vote/unpause packets,1b finalized before9b, then ONE bootstrap AFTER BOTH succeeded. Final bootstrap original`4U396gZRV9cRpdAPHgBoQsRLzh7gDKw4DWbpiUgMTJpDmUtUx6yzYXRCQTE721nZoc8USqGw7icc66Ph6HYkwY3s` included458689263; final63 context458689277/Clock1793405257/epoch1074. Principal=HWM10000000000, recognizedPending0, JitoSOL0; pause false, unchanged Program/ELF/ProgramData/Vault0/six-guardian4-of-6/economics/recipients. Source254332068807/G0995720640/H2650240. Actualfees80000 (Source5000/G075000), external Squads rent7884160; full10b contribution preserved. This completes ONLY the exact11-operation subset, not staking/yield/distribution or the entire functional-trial mission.

Exact package`f5985079e1e9f3813ba18e8c3751666915db15a772fa72a816692f38517874df`, once`c5889dbfd6bab689c90adf5a10528d57bd5b5047027e6084997f529347799b70`; strict exact-B/SELF invocation reviewed and used without-I/-S. Owner67487/worker67493/Source child actual waits0/normal exits, no kill/survivors, emptystderr; rootwait0/391.030624s, owner389.100980s/peak499015680B/minfree13588463616B. All45records/272sidecars/178397218B and anchor replay verified. [Root terminal](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-b/functional-root-owned-invocation-terminal.public.json), SHA`825e315fad657a2c285dc8ebe72e8c131620b72ffa46104f57d62cc3ba6b5071`. Fixed23:59:40–00:29:40UTC window/grants/rights remain consumed regardless unused time/budget; zero further startup/retirement/replacement/reentry. Preserve A once/HOLD/killed-worker proof and old945 normal-exit/noninclusion/finality/fees UNKNOWN, all40000UNKNOWN/370000reserve unchanged. D085 full11 host/build/runtime reused; only independently reviewed B path/hash/authority assertions changed. No unchanged tests, generic framework, dependency or production-program change. A pure public-data AST projection refusal before any B activation files is retained separately; no live retry or time renewal followed.

**Next bounded condition: read-only observation of stake eligibility under the unchanged no-loss rule; NO further writes now.** Final retained public poolT4439319728702/S3309279700109=mintsupply/epoch1074/zeroSOLfee/noSOLauthority/gcd1 confirms minimum exact no-loss lot4439319728702lamports (4439.319728702SOL). Converting current10b would book9999999999 (one-lamport loss), so staking remains BLOCKED; adding another10SOL would not fix it. No forced staking, extra funding, guard relaxation, DEX or upgrade. Do not infer future ratio eligibility, returns/payouts, a new10day wait from initialization, or an observation schedule. Execution is STOPPED after successful consumed B; no automatic monitor or new live scope. **M4 TECHNICALLY_INCOMPLETE/OPEN_UNWAIVED; M5/public NOT_READY; founder acceptance separate. No Mainnet or main publication.** Older entries retain historical scope.


## D086 accepted: one distinct namespace-B startup — 2026-10-31 Europe/Warsaw

**CONFIRMED policy / exact B implementation and activation OPEN.** The founder directly approved “Autoriser ce démarrage unique” against [reviewed cardv2](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-startup-zero-original-disposition.proposal-v2.md:5), SHA`a5c116354f1b26fb0fe97fd33b642a26d6209d80df52aa4cd08e4f944bb5a866`; independent card review`69175efc86be1ab88e19533bec4b498c6434251877e4db36fa3869182de0edf1`. [Durable direct receipt](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/founder-functional-startup-b-approval.public.json), SHA`e28c14b165d2a8a6b9dfcdf6c68abc7ff4381a78fee84ed6b2e8ee6509d44b1d`, recorded2026-10-30T23:53:39UTC (2026-10-31 00:53:39 Europe/Warsaw). D086 permits ONE new namespace `/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-b`, scope`PIV1_D083_FUNCTIONAL_TRIAL11_TESTNET_20261030_B`, distinct Source sub-scope, exact strict parent argv`/usr/bin/python3 -B SELF_B`, and explicit D085 policy rebinding. NO-I/-S, weakened matcher, A rerun or further automatic startup attempt.

A's actual startup exited1/worker killed-9, exact thrown predicate UNKNOWN, no engine directory/anchor/Source inputs/auth/attempt and source-bound ZERO new engine RPC/original/native/send/fee reservation. Preserve its once/HOLD/grants/fixed23:35:42–00:05:42UTC window and every raw proof unchanged and consumed; old945 normal exit/finality/noninclusion/fees remain UNKNOWN, all40000UNKNOWN/370000reserve retained. D084 paused initialization/heartbeat remain finalized and consumed.

**Next bounded step:** project ONLY reviewed namespace/scope/authority receipt/sourceCommit/hash literals of qualified executorV11/ownerV9/Source child, independently review the exact B package/parent argv, reuse unchanged D085 full11 host report`ef1ea8562b8a0f5480f34fa7bc3955b49e15d7700063a325cfe8a434099a9120` and review`e29057fbf8e9953ac54c742f78b1fd7c65a5476f60e0e1b2faf75867f4ea688e`. No unchanged tests, launcher framework, algorithm or signing-route changes. After acceptance/static readiness/independent exact package review, fix ONE new B T/E<=1800s window durably at technical activation, then exact new binding/active/native grant/Source root grant/readiness/rights and owner-only once. No B live window/grants/rights/once exists at this checkpoint. Source control stays UNKNOWN until exact new signature verified before send.

Same11 native calls/11 sends/16Ed slots; Source10b→H2; seven Squads unpause packets;1b finalized before9b; ONE initial bootstrap only AFTER BOTH. Fee cap110000(Source10000/G0100000), external rent7884160, G0floor994885000+370000reserve/H2floor650240, unchanged10SOL full contribution. D085 full Node/fixed history/current sidecars/raw journal/anchor/dynamic1s40/durable-original/at-most-once/Ed/CPI/full63/closing-audit gates and accepted old-finalized-sidecar delayed-detection risk remain exact. ZERO replacement/retirement/reentry or further startup on B failure. No staking/extra funding/economic/Mainnet/main changes; M4 OPEN_UNWAIVED/public NOT_READY; founder acceptance separate. **Actual execution STOPPED pending exact B review/activation; this policy is no live trigger.** Older sections retain historical scopes.


**ACTUAL namespaceA startup HOLD / scope CONSUMED / no transaction engine — 2026-10-30.** Root's ONE actual invocation26042 exited1 with generic ValueError. The recorded parent command added Python-I/-S to-B/SELF, whereas the unchanged frozen trusted-parent contract requires exactly python,-B,SELF. This is a definite invocation incompatibility and root's mistake; the generic output does NOT uniquely identify the throwing predicate. Parent66483 cleanup killed worker66488(-9), actual normal worker exit FALSE/no survivors; resource elapsed2.703641s/peak120504320B/minfree13775089664B. [Independent actual startup review](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-trial11-actual-startup-hold-independent-review.public.json), SHA`a3e9913d819d5bc74319b0cdbe3e3460675d234973c5d0bfd667f82d5376af7c`; [root observed terminal](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-root-owned-invocation-terminal.public.json), SHA`152a6575a0a0507f4ebff4e099596c2ffc3ce921718cf719ed2a882293bd4f46`. Frozen source ordering/no-delete and absence of engine evidence/anchor/Source input/auth/attempt support ZERO new engine RPC/original/native/send/fee reservation; do not invent new fee/finality uncertainty or a normal killed-worker exit. All old40000UNKNOWN/370000reserve remain.

Package`e278b70a9f2f6bc8db55b05507abfa66c075bbc7588c661d48b4308116a34c4d`, active`0f093a3b8617d4ca6ec23176f3848a3ffe264e21ef0840587eee819b6bc01349`, consumed once`d4e295d1a38747aaced28ebb70a637a1f6ad26434cc167b9594e25776258acd1` and HOLD`bfa8bf0404450cbd9d2d3923713f615a5f6f99f15856276c377e55f1614b15b2` remain unchanged. Its23:35:42–00:05:42UTC time/rights are consumed despite unused time. No rerun, rename-around-HOLD, alternate flags, repair or new scope was executed. The earlier data-projector str(expiry) refusal was preserved; it changed no runtime code, package/binding/window bytes or qualification. The D085 full11 qualification remains accepted at its exact scope; it does not authorize reentry after this actual failure.

**Next bounded action: ONE explicit founder startup-disposition decision** on [reviewed cardv2](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-startup-zero-original-disposition.proposal-v2.md:5), SHA`a5c116354f1b26fb0fe97fd33b642a26d6209d80df52aa4cd08e4f944bb5a866`; [independent card review](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-startup-zero-original-disposition-independent-review.public.json), SHA`69175efc86be1ab88e19533bec4b498c6434251877e4db36fa3869182de0edf1`. PROPOSED ONLY: ONE distinct namespaceB/Source scope, exact-B/SELF parent command and unchanged strict matcher, explicit new once-fixed<=1800s technical window after approval/readiness, explicit D085 rebind, same11sends/16slots/10b/110000fees/7884160rent/zero further startup retries or transaction replacements. Reuse unchanged full11 host; independently review only changed public namespace/authority/hash/argv bindings, no algorithms/framework/repeated unchanged tests. All A evidence/once/HOLD/time and old945 uncertainty stay immutable. No B authority/time/grants exists yet. **D084 initialization/heartbeat remain finalized/consumed; actual unpause/1+9/bootstrap/staking NOT performed. Execution STOPPED; M4 OPEN_UNWAIVED/public NOT_READY.**


**D085 dedicated11 qualification CONFIRMED; exact activation OPEN — 2026-10-30.** The one approved affected host completed with owned wait0/284.252753s/networkDENIED/empty stderr/no resource stop, peak320528384B/minfree13779288064B. [Independent actual review](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-trial11-D085-actual-host-independent-review.public.json), SHA`e29057fbf8e9953ac54c742f78b1fd7c65a5476f60e0e1b2faf75867f4ea688e`, binds report`ef1ea8562b8a0f5480f34fa7bc3955b49e15d7700063a325cfe8a434099a9120` and monitor`c827257a2da52534617ecd17cb17c56bf097f1697510e46197b4c4b5e3a3ba50`. All11 MOCK transitions/80000mockfees/16signature slots and the45-record/272-sidecar/178316460B terminal inventory passed. The22 actual admission samples were below1s, maximum0.652993235s/observed margin0.347006765s; host-only timing is no future guarantee. Seven isolated proof-failure journals remain HOLD before any next FINALIZED/cursor/result, among35 boundary assertions including one permitted-deferral check. Full Node/fixedhistory/current bytes/rawrecords/anchor/cold closure protections, actual harmless Source exit1 versus killed-9/timeout custody and terminal externalSource-leaf/empty-stderr checks passed. Source/worker helper observations remain helper fixtures, not production reaping/authority proof.462source audits/24real prior signed-packet checker calls/13historical semantics; all new positive crypto/native/TLS/chain/authority remain MOCK. No actual new keys/signatures/sends/finality/fees follow from qualification.

Frozen executorV11 SHA`deeec4132efb7e57342774cdff6045db231739c24dd206205620365e84f6e942` and ownerV9 SHA`d2ddfb66772fad082bf81b0b14915bbf87ec41e5c3fb02a202f8664f3bc50b7b` implement ONLY accepted D085: private immutable proof for exact bound packet/lifetime/closed inventory, no caller/global/persisted/cross-original proof, all errors invalidate it; full audit before EACH original and BEFORE ANY FINALIZED/cursor/RESULT. Every current/unfinalized/rawjournal/anchor/Node/fixed D084+old945/source/build/dynamic1s40 control remains fresh. Accepted risk remains delayed detection of older finalized-sidecar corruption after current native/send, followed by closing HOLD. [Qualified INERT package](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-trial11-D085-qualified-inert-package.public.json), SHA`d1e4ec83d4c886e20977eeb640a6612653644950e018817b0d4f5f1416672d83`, preserves146fresh history pins/25source/132build, existing ELF/63baseline/identities/caps, sourceCommitE4/DCb907, notBefore=expires=0. No active time, grants, rights or once; actual owner directory empty and Sourcecontrol UNKNOWN. [Independent inert review](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-trial11-D085-qualified-inert-independent-review.public.json), SHA`b55e2cc2e4ad87e921aac576a64a4fdf943e5adbb4316ca6439e96146cf1b98f`, is GO only for that inert package. Existing passing production/Bank/build evidence reused; no unchanged test rerun, launcher rebuild, dependency change or actual RPC/private operation in this host.

**Next bounded D083/D085 action:** independently review the qualified inert package, freeze ONE new technicalT+1800 window and exact current-HEAD package/binding/active owner/native grant/separate Source root grant/independent readiness/distinct rights, then ONE actual11-operation run only if all fresh admission gates pass. The standing mission needs no repeated founder approval: Source10b→H2; seven-packet Squads unpause;1b verified before9b; ONE bootstrap AFTER BOTH. Same110000fee reservations/7884160external rent/16signature slots/zero replacements; old945/40000UNKNOWN/370000reserve and every consumed scope/failed host preserved. No staking in this scope; last no-loss lot4439319728702 still blocks10SOL. **D084 initialization/heartbeat remain finalized/consumed; unpause/contributions/bootstrap/staking not yet performed. Actual execution is stopped pending exact reviewed activation; M4 OPEN_UNWAIVED/public NOT_READY; founder acceptance separate.**


**D085 exact timing policy CONFIRMED; implementation/qualification OPEN — 2026-10-30.** The founder directly approved ONLY the reviewed657705 finalized-sidecar timing proposal. [Durable direct approval](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/founder-functional-closed-history-timing-approval.public.json), SHA`050f73e6585517a2a514ec6df5988414fa42ee8c0947396793e564173b60eab4`; see D085 in the decision register. The new eleven-operation D083 scope may defer older current-scope FINALIZED sidecar byte reads within ONE original using a private immutable in-process proof, with full replay before EACH original AND BEFORE ANY new FINALIZED/cursor/RESULT. Explicit accepted risk: later old-sidecar corruption may be detected after current native/send, then HOLD before closing/dependent progress. Full Node/fixed D084+old945 history/source/build/current-unfinalized/raw journal/anchor/loadedfacts/inventory/dynamic1s40 controls remain fresh every guard. No persisted/global/caller/cross-original proof, repair/adoption/retry or replacement.

**Next bounded step:** implement ONLY this new timing component in the dedicated exact63/11-operation executor, independently review it and perform ONE affected qualification before any exact activation. Policy approval is not code validation, time, rights or a live trigger. Preserve failed host-c/earlier failures, old945/40000UNKNOWN/370000reserve and consumed D084/old scopes. Same10SOL/11sends/16signature slots/110000fees/7884160rent/zero replacements, ONE bootstrap AFTER BOTH1+9 contributions; protected staking remains blocked at the last ratio. D084 initialization/heartbeat stay finalized; no actual B original/grants/rights/once exists. No new private/sign/send or economics/Mainnet/main action. **Actual execution remains stopped pending technical qualification; M4 OPEN_UNWAIVED/public NOT_READY.** Older sections retain their historical scope.


**D083 continuation STOP / new security-policy decision OPEN — 2026-10-30.** D084 paused initialization and heartbeat remain CONFIRMED/CONSUMED. ONE corrected public63 observation completed with actual wait0/2.027262s, empty stderr/no survivors, at458669087/Clock1793400865/epoch1074. [Actual63 review](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-public63-actual-independent-review.public.json), SHA`1f6a5dfc64fdb2c515bfb3cc7797f5cd8aa3e128ea5997ce291c8447e30170c9`, confirms the exact source-derived authority PDA is RPC-null, all61 non-Clock prior accounts unchanged, G01003679800/H2650240/Source264332073807, unchanged rents/paused16/ELF/Squads/absent transaction2+proposal2. Source control remains UNKNOWN; no account creation or funding follows from PDA absence.

The dedicated11-operation libraryV8/ownerV6 corrected a genuine omitted bootstrap message role by covering63 accounts and checking every message role before originals. Affected **host-c FAILED**, after6 MOCK finalized originals/native/send and12 admissions; phase7 reserved but stopped BEFORE native at unchanged1s freshness. Response-durability guard1.037919933s at about102.7MB current evidence; actual wait1/158.012694s/networkDENIED/no resource stop, peak315121664B/minfree14005129216B. [Actual failed-host review](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-trial11-host-c-actual-independent-review.public.json), SHA`cced3a9d3f881fd06be80cea5c300ccad3c9012277d6eccc48477ecd759df89b`. Full bootstrap/45-record terminal/remaining custody qualification NOT reached. Earlier binding-publication host-a, missing-role host-b and pre-RPC canonical-format failure remain preserved; corrected RO63-B succeeded. No actual B original/private/sign/send or new financial uncertainty; all actual B controls/grants/rights/once remain absent and owner directory empty. Unchanged production/build/Bank evidence reused; no unchanged suite, generic launcher rebuild or dependency change.

Incremental optimization stopped as AGENTS requires. ONE read-only assessment of pinned official CLI4.2.0 found no compatible stock arbitrary-sign/send route for all11 exact messages/original custody/maxRetries0; retaining the controller supplies no demonstrated timing improvement. [Independent CLI assessment](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-trial11-official-cli-independent-review.public.json), SHA`825f706174fde75e2a831432d37e0306c263ca335f8a1e29f9785885bf82a759`. **Next bounded action: ONE explicit founder security decision on [exact proposed timing card](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-trial-finalized-history-audit-timing.proposal.md:5), SHA`65770506a1059e007befcd949cffcd1ca1818adf4174c1ce84aa31aa5c492aef`; NOT accepted or implemented.** Only this new scope's already-FINALIZED sidecar bytes could defer audit within an original; full audit before EACH original and before ANY FINALIZED/cursor/RESULT. Node/fixed D084+old945 history/source/build/current-unfinalized bytes/raw journal/anchor/dynamic1s40 remain fresh every guard. Explicit risk: old finalized-sidecar corruption may be detected AFTER the current native/send, then HOLD before closing/dependent progress. D075 Buffer-only exception cannot be inherited. If accepted, implementation/independent review/ONE changed qualification/exact finite live binding remain required; policy alone is no live trigger.

Independent [policy-card review](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-trial-finalized-history-audit-timing-independent-review.public.json), SHA`947d4ca2f158598ad52df63df3c280062107418b7faf551bba20c3f7a4eec785`, is GO only to request that ONE security decision; no policy acceptance or live permission follows. Standing D083 retains the exact Source10SOL→H2/seven-packet Squads unpause/1+9/ONE bootstrap AFTER BOTH mission: maximum11 sends/16signature slots/110000fee reservations/7884160external rent, ZERO replacements; old945/40000UNKNOWN/370000reserve and every consumed scope remain intact. The same4439319728702lamport no-loss lot blocks protected staking within10SOL. **No unpause, contribution, economic bootstrap, stake, Mainnet or main publication occurred. Actual execution is stopped; M4 OPEN_UNWAIVED/public NOT_READY; founder acceptance separate.**


**D083 remaining functional mission: current public62 CONFIRMED; execution implementation/review OPEN — 2026-10-30.** ONE reviewed read-only10method batch completed with actual ownedwait0/2.091925s/empty stderr/no resource stop or survivors, peak108253184B/minfree14303887360B. [Actual observation](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/public62-observation-a/functional62-observation.public.json), SHA`5738d6a1a9e598be02162bfdc6ab9b461fe263488a15898f900eedd701f3801a`; [independent actual review](/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-public62-actual-independent-review.public.json), SHA`6424826a01f29dab6471525daca91236595e018fb313f92f5626b5dd56140656`. Coherent finalized458656448/Clock1793398112/epoch1074 confirms exact initialized16 paused zero-economic accounts/heartbeat, deployed ELF/Vault0, sixguardians/4-of-6/currentindex1/stale0 and new transaction2/proposal2 absent. Pinned existing pause planner derives `FhtoZxf2iwLAexce3MQCmVmvC6SDyo19WK3P8yzgF36r` and `FcH32yLmpQYvxuFS6duu5QM7SQaLAtPvfVMgHD4e2mi7`; no new identities created.

Contextless runtime rents650=3952240 and646=3931920, total7884160; observed G01003679800/H2650240/Source264332073807. Proposed coherent11-original/16signature-slot path is Source→H2 exactly10b, seven-packet governed unpause,1b then9b contributions with exact intervening verification, then ONE initial bootstrap after both. Expected80000fees; proposed new110000cap splitSource10000/G0100000 plus exact rents; G0 conservative995695640 remains440640 above994885000floor+370000reserve. All amounts are external fees/rents or full contributions, never netted. Current pool bootstrap epoch/supply/identity predicates pass; T4439319728702/S3309279700109 still blocks positive exact no-loss staking within10SOL. Sourcecontrol remainsUNKNOWN until a NEW exact reviewed signing route/signature. New finite executor, affected qualification, exact messages/funding/resource/expiry/package/independent readiness and distinct rights remainOPEN. This observation supplies no blockhash/fee quote/private/native/send/simulation or live authority; current admission must refresh state/Clock/rents/fees/1s40. D084 and old grants remain consumed; old945/40000UNKNOWN/370000reserve remain unchanged. **Paused initialization/heartbeat CONFIRMED; unpause/contributions/bootstrap/staking not performed; M4 OPEN_UNWAIVED/public NOT_READY.**

**D084 actual completion CONFIRMED; scope CONSUMED — 2026-10-30.** The one fixed21:48:34–22:18:34UTC scope executed exactly once: stored paused initialization945 finalized at458652312 (10000lamports), then paused heartbeat946 at458652528 (5000). All16 initialized accounts have exact owner/rent/bytes and zero economic balances/obligations; Squads transaction1 is executed with four approvals, the same frozen initializer/Clock and existing6guardian/4-of-6 authority. Heartbeat updates only guardian0 activity at period0. Final full60 context/Clock458652539/1793397261; G0=1003679800, H2=650240 after25384760 initialization rent. Two native calls/three independently verified Ed25519 signatures/two sends, actual fees15000. [Actual independent closure](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/d084-completion-actual-independent-review.public.json), SHA`4f62d9bcf2b493d177d9f7db65786a68b02a3713f04245c357e3f3a75a826dd2`; exact signatures, original wires, compiled41CPI initialization/empty heartbeatCPI, all raw readbacks and balance vectors are retained there. Accepted ELF/ProgramData/Vault0 unchanged.

Actual owner/worker61917/61923 have normal worker wait0, typed terminal0 and root-observed outer setsid--wait exit0; empty stderr/no cleanup kill/no survivors. Runtime122.022416s, peak474161152B/minfree14315413504B;9records/55anchored sidecars/37875236B, anchorSHA`8353e97c288e55bf3058ef59c47a4380c46a7fd29e6c3e584c0b05d22216e5c5`. PackageSHA`507a5f84fdb61480437505f0b5b2911696284a304cba6d95356bf931ffb76104`; consumed onceSHA`67e1c9b04da9def3442f23b9645b06d5e9a0ea15ec1182a8d90ee29a7d69e7f3`. No reentry or further retirement/replacement; unused expiry grants nothing. Old945 original/HOLD/finality/noninclusion/fees/worker-normal-exit stay UNKNOWN, with40000historicalUNKNOWN/370000reserve preserved. Actual callback ages were not persisted; earlier mock margins are not live measurements. Unchanged build/runtime/tests reused; no production/toolchain/dependency change or unchanged test rerun.

**Next bounded D083 action OPEN:** prepare and independently review one coherent finite continuation: exact Source→H2 funding for10SOL, seven-packet Squads4-of-6 unpause,1SOL contribution and exact verification before9SOL, then ONE initial recognized-pending→principal bootstrap after both. Derive transaction2/proposal2 and observe coherent full62/current rent650+646 without signing first; all new funding/control/fees/rents/rights/time/source/1s40/original/receipt/HOLD gates remain mandatory. D084 controls are consumed, not reused. No Source funding, unpause, contribution, economic bootstrap or staking occurred yet. Protected Jito staking remains conditional on actual epoch/fee/rounding/HWM predicates; do not force the known one-lamport-loss ratio. **Deployment and paused initialization/heartbeat CONFIRMED;10SOL trial OPEN; M4 OPEN_UNWAIVED/public NOT_READY; founder acceptance separate.**

**D084 corrected dedicated qualification CONFIRMED; exact live binding OPEN — 2026-10-30.** New two-operation library `execute-d084-completion945-946.source-v3.py`, SHA`716d010a5c456777d285459ebaabfdf836211c4ad60edc93f5465ed55d0cd07c`, and owner `execute-d084-completion945-946-owner.source-v4.py`, SHA`a952fdfc2ecd74a00f1d17c0b0b9130783772400c4ebf6efdd86322e0522dff3`, use a fresh9record journal/null parent tail and the immutable stored initializer. No consumedA construction/reopen/funding-launcher replay. Own historical semantics/financial vectors are rederived before EACH new original and terminal; EVERY selected historical/unfinalized byte, Node, source, build, current raw Store/anchor remains fully read+hashed at EVERYguard, with cheap old945 identity/HOLD checks. Immediate corruption detection,1s40/at-most-once/exact signatures/CPI/full60/original-only recovery are unchanged; no D075 timing exception or caller/persisted/global proof.

**Actual affected HOST-b PASS, explicitly MOCK effects:** [report](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/d084-completion-changed-host-b/capture/host-result.public.json), SHA`a10a938f7faa32c33e764802f2a38ca2aaf0a41531bd416ec4093a443c06313b`; [independent actual review](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/d084-corrected-host-actual-independent-review.public.json), SHA`0fe97f23831ed7ef86741b2fd0fa1b3b67e4db3fa0999f0be45944c89e8d7a2b`. Ownedwait0/92.229149s/networkDENIED/empty stderr/no resource stop, peak314851328/minfree14356815872. Two mocked operations/15000fee ledger/H2floor650240,9records/55anchored leaves/37853012bytes,143full source audits/4semantic replays/27real prior signed-packet checker calls/15refusals. Four native/send sample ages are0.594305/0.638649/0.627593/0.640791s; worst observed margin0.359209s is not a future performance guarantee. Immediate old-finalized, old945 unresolved, current-sidecar and loaded-semantic corruption refusals pass, alongside nonnull-old-receipt/new-receipt strictness, funding floors/count/ALT/CPI/age. Real harmless child exit1 is durably normal=true; killed-9 is normal=false; both survive a later synthetic guard failure. Actual new authority/native/positive crypto/TLS/chain remain fixtures; target/CPI positives mirror source; owner helper/data-view/metadata checks do not prove live activation or custody. No actual new signatures/finality/fees/state or runtime readiness follow. Reuse unchanged accepted build/Bank/tests and22source/132build/ELF bindings; no new framework/dependency/build.

**Failed first HOST-a retained unchanged:** ff86c58f/owner7165893e stopped before any mock native/send at strict1s; wait1/35.176739s,9real prior signed-packet checker calls/5early refusals, mock-native0/send0/fees0/no resource stop. [Failure](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/d084-completion-changed-host-a/capture/host-result.public.json), SHA`75c1fef55f004fe75828e7f8ef9d7d136e89726953d5c028be996c0bcfd95c08`. Late946/owner/wait cases were not reached. One response postguard measured0.895068s plus parsing/full60 predicates crossed1s; exact split is unmeasured. [Correction](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/d084-host-failure-boundary-assessment-correction.public.json), SHA`bb22985f16ed1efa97326fe01acdca1a563873f5d69b0fff51b2b93cade85d62`, retracts an initial two-audit explanation: capture actually performs ONE postguard. The affected correction removes duplicate JSON interpretation while keeping every raw-byte audit fresh; source reviewa5aebc2c. The owner's required data-view packageSha256 field and engine.read interception in unexecuted fixtures were fixed before HOST-b. No identical failed run or unchanged suite was repeated.

**Next covered by D084/D083:** [qualified INERT package](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/d084-completion-qualified-inert-package.proposal.public.json), SHA`83b41285c107351993878eb0a69d41f268d7e89ed166a854a91bbad80ae86733`; [independent inert-package review](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/d084-qualified-inert-package-independent-review.public.json), SHA`90888802c7ba1ebfb656bbe851bd04ad214b1ef5b838b85b074e260b1f1490c3`;123fresh history pins/132build pins, sourceCommit6001b19, exact empty directory dev64770/ino5223078/uid1001/0700. Expiry/notBefore0 and no new activation/grant/rights/once/private/RPC/native/send. Bind ONE new fixedT+1800 window, exact authority/package/active controls and independent readiness/activation review, then ONE actual trial. Preserve oldA/945 HOLD,40000UNKNOWN/370000reserve, original945 worker/finality/noninclusion/feesUNKNOWN and frozenClock/seal. No new founder approval is needed within the accepted exact exception; any additional retirement/replacement remains unauthorized. **Deployment CONFIRMED; initialization/trial OPEN; M4 OPEN_UNWAIVED/public NOT_READY.**

**D084 security exception CONFIRMED; two-operation technical readiness OPEN — 2026-10-30.** Founder directly approves the exact reviewed f162701e proposal once; [durable reply](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/founder-original945-security-approval.public.json), SHA`e595a22071bcbd38b7734a932134958951eba8806363445bad41bf68629eb5e9`. Only old945 may receive this disposition despite missing worker-exit/noninclusion/finality/fee proof; allUNKNOWN/HOLD and370000reserve remain. A distinct new scope may execute the same stored initializer945 then paused heartbeat946, at most2native/3signature slots/2sends,20000new fee reservations/110000old+new,25384760H2rent/floor650240,0further automatic retirements/replacements. Small dedicated implementation/changed qualification/independent readiness/exact source/history/package/once/rights and one new fixed1800s window remain OPEN; no new activation or effect occurred at this checkpoint. Full fresh Node/source/build/current/unfinalized proofs,1s40,at-most-once intent, exact original signatures/receipts/CPI/full state and durable actual worker exit are unchanged. No old grant/expiry/Clock/seal renewal, repeated unchanged suite, generic launcher rebuild or security-timing exception. **Deployment CONFIRMED; initialization/trial OPEN; execution stopped pending technical readiness.**


**Missing security decision; concrete proposal OPEN:** [one original945 disposition and two-operation completion](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/original945-security-disposition-and-two-operation-completion.proposal.md:5), SHA`f162701e541cf1986878df2e1505b5dcad14d12241b53f8f2de48b7e7bf3c0fa`; [independent proposal review](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/original945-security-disposition-proposal-independent-review.public.json), SHA`8e6fd73d336e82d4f33c57a6ee7325743fb0ecf29dba6b11bc679b77cc3fac36` (GO proposal only, effect readiness OPEN). Explicitly accept missing worker-normal-exit/noninclusion/finality/fee evidence for this ONE expired original only, retaining its HOLD and10000uncertain fee. Proposed distinct scope: stored sealed initializer945 plus paused heartbeat946,2native calls/3Ed25519 slots/2sends,15000expected/20000maximum new fees,25384760H2rent/floor650240,old90000+new20000 reservations at most110000,40000UNKNOWN and370000conservative reserve preserved;0additional automatic retirements/replacements. New1800s window freezes once after policy approval and exact technical readiness, never renews oldA. Assess the existing pinned official web3.js1.98.4 pure transaction codec with existing native backend/fixed one-HTTP transport; no SDK hidden retry/sendAndConfirm path. New short owner/journal, full fresh selected proofs/Node/build/current raw/anchor/1s40/crypto/CPI/original-only receipts remain mandatory. Effect implementation/qualification/final readiness remain OPEN; policy proposal is not a live trigger. The standing D083 later10SOL mission remains separate; no unpause/contribution/Source/stake execution is requested by this exception.


**Nine preparation operations CONFIRMED finalized; initializer945 HOLD — 2026-10-30.** ONE D083 scope936..946 was activated with fixed20:34:35–21:04:35UTC window and is now CONSUMED. Operations936..944 finalized with exact receipts/readback and80000lamports fees; both D062 recipients received650240 each, frozen313B initializer/1445B compact seal was independently reviewed before storage/votes, and four Squads votes are approved. Original945 signed and durably recorded, then `fresh_sample_aged_hold` stopped before its send callback; no946 heartbeat. Exact initializer/Clock/tx1/ALT remain immutable. Original945 finality/noninclusion/fees UNKNOWN; preserve its10000reservation plus historical30000UNKNOWN and360000reserve (aggregate conservative reserve370000). Actual outer exit1; worker wait UNKNOWN; all owned effect processes gone. Old scope cannot reenter or replace the original. [Actual independent closure](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/tail-nine-finalized-and-945-hold-independent-review.public.json), SHA`4dcbe05df0c23a952825b8b4e459d53dc795bdc6164f06ea862a1b304721a929`.

ONE reviewed six-method read-only observation completed HTTP200 but failed strict result qualification because getTransaction id3 lacks both result and error. Literal raw retained, no retry: hashFalse/context458638383, height410062714>original lastValid410059321, status[null]/context458638384 and full60/context458638383 are available separately. Missing receipt is MALFORMED/UNKNOWN, not result:null, finalized or fee-zero evidence. Separate retained-only assessment CONFIRMED exact pending PRE945: deployed ELF/Vault0/ALT/tx1 unchanged, proposal status3/four approvals, all16 PIV targets absent, G01003694800/H226035000/Source264332073807 at Clock458638383/1793394170. [Assessment](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/original945-retained-assessment-a/assessment.public.json), SHA`d07e0acdcd262b7643ce860b717d4f6f81f5e1c493ff10e0b8cb738650918933`; [independent actual review](/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/original945-retained-assessment-independent-review.public.json), SHA`f8eac78b710746840c0aff6ad5eb88a2b65a7b77865d94690eba279d5463a8de`; owned0/0.523867s/networkDENIED/empty stderr/no resource stop/peak64962560/minfree14426136576. No second RPC/private/native/sign/send. A fresh initializer original would need an explicit narrow security disposition beyond D083 original-only recovery/zero replacements; D077/D080 upload exceptions do not apply. Assess one simpler dedicated945/946 path with existing pinned tooling, no old eleven-operation launcher optimization or new audit-timing exception. D083 still covers later reviewed10SOL mission preparation; staking blocker remains. [Current checkpoint](PIV1_PILOT_STATE.md#nine-finalized-initializer945-held--2026-10-30). **Deployment CONFIRMED; initialization/trial OPEN; M4 OPEN_UNWAIVED; public NOT_READY.**


**Dedicated936..946 local qualification CONFIRMED — 2026-10-30; final exact D083 binding/readiness OPEN.** Library844beffc/parent7501ddf4 preserve deployed artifact/identities, full Node/source/build/selected history/current Store audits EVERYguard, immutable post936Clock seal/independent review before937,1s/40/durable originals/UNKNOWN-HOLD. ONE corrected networkDENIED HOST PASS257.219s/wait0/315162624peak/14601613312free:11 MOCK phases/95000fee ledger/H2floor650240,381audits/46records/8refusals. Reportd721351c/independent actualreview4862d50e. Actual authority/private/native/positivecrypto/TLS/chain remain MOCK and positive target/CPI fixtures mirror source; no live/readiness/runtime proof. Worst callback0.939329799s has only60.670201ms observed host margin, no future liveness guarantee or relaxed gate. Failed initial0.2605s wrong-cwd HOST-a is preserved; corrected caller only, no unchanged suite rerun. Next ONE exact finite11native/11send/110000fee/47680880rent/1800s/1GiB package+immutablewindow/newrights/readiness under standingD083, without another routine founder approval. All operational controls still absent at this checkpoint; no new chain/private/sign/send. Old30kUNKNOWN/360kreserve/consumedrights preserved; later10SOL mission bindingOPEN/captured staking blocker unchanged. [Checkpoint](PIV1_PILOT_STATE.md#dedicated-paused-initialization-tail-qualified-exact-d083-live-binding-next--2026-10-30). PublicNOT_READY/M4OPEN.


**Captured post935 public state reviewed — 2026-10-30; D083 dedicated initialization stage IN PREPARATION.** One60-account/10-rent batch retained at finalized458615112/Clock1793389086/epoch1074 confirms deployment/ELF/Vault0/six-guardian/threshold4 governance, currentindex0/next1, warm ALT16 and16 virgin PIV targets. Original local-permission and post-capture field-name failures stay FAILED; one separate networkDENIED offline assessment9c72aa69/independent actualreview6cff7da9 confirms the captured facts, without another RPC or scope adoption. Existing G0/H2 can fund recipient prefund+nine Squads initializer packets+paused heartbeat (936..946): H2outflow47680880 leaves650240; bufferrefund8559800 goesG0; expectedfees95000/conservative proposedcap110000. Exact new package/finite rights and review remain OPEN. Source264332073807 has an unexplained+10SOL; cause/currentcontrol UNKNOWN, no PIV principal credit. At captured Jito ratio, no positive amount≤10SOL or20SOL passes initial strict no-loss staking; full10SOL loses1lamport. Preserve SOL custody/HWM, do not force stake or increase budget. Continue the independently safe initialized-paused stage under the consolidated D083 mission; later exact Sourcefunding/unpause/1+9/ONEbootstrap AFTER BOTH remain to bind, without routine founder reapproval. Historical30000UNKNOWN/reserve360000/consumedW935 rights unchanged; no new effect. [Current checkpoint](PIV1_PILOT_STATE.md#captured-post935-state-reviewed-bounded-paused-initialization-in-preparation--2026-10-30). LimiteddeploymentCONFIRMED; initialization/trialOPEN; publicNOT_READY/M4OPEN. Earlier entries historical.


**D083 advance authority CONFIRMED — 2026-10-30; initialization/first10SOL exact package OPEN.** New direct approval covers reviewed external recipient/operational funding, Squads initialization paused/frozenClock, heartbeat, governed unpause,1SOL then9SOL after firstsuccess, ONE initial bootstrap AFTER both, protected Jito staking when rules permit. Exact funding/control/fees/rents/messages/time/rights remain to be reviewed; no new chain effect. Source4WK control is separate from six-role backend. D061/D062 recipients supersede oldvault1/2 profile; old935/W rights/HOLD/30000UNKNOWN remain consumed/preserved. NextONEreviewed60-account/rent/protocol observation, then coherent exact package underD083 without routine reapproval. [Current checkpoint](PIV1_PILOT_STATE.md#d083-advance-authority-initialization-and-first10sol-trial-preparation--2026-10-30). LimiteddeploymentCONFIRMED; publicNOT_READY/M4OPEN. Earlier entries historical.


**LIMITED TESTNET DEPLOYMENT CONFIRMED — 2026-10-30; atomic935 CONSUMED_COMPLETE / STOP before936.** Accepted892352-byte ELF is executable at `GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux`, exactPD/Vault0 authority/6guardian-4threshold verified. Original finalizes458605256/exactsixsignatures+wire/compiledCPI/full60/fee30000; one native/send,35.732s, parent+workerwait0/helpersgone; detachedouterOSexitUNKNOWN retained. G0995215000/H248331120, H2net873760; old30000UNKNOWN/reserve360000 and all holds preserved. Independent actualrevieweb5caf9e. Rights/once consumed: no further935/936+ execution. M4 OPEN_UNWAIVED; M5 public/functional NOT_READY; founder acceptance OPEN. [Canonical completion](PIV1_PILOT_STATE.md#verified-limited-testnet-deployment-and-atomic-squads-handover--2026-10-30). Earlier entries historical.


**Captured unsigned935 effects reviewed — 2026-10-30; exact live package pending / NOT DEPLOYED.** Preserved146d scope remains FAILED on parsed-vs-compiled CPI; separate offline assessmentc1ae820c/independentreviewea2a81bd confirms all14 simulated accounts/fullPD+ELF/Vault0/exact parsed CreateAccount/30000fee/873760H2net, ownedwait0/0.267s/networkDENIED. Compiled vector/third operand/actualfees/finality/finalized absence remainUNKNOWN; simulated zeroBuffer/defaultVault0 are explicit representations. No third simulation or actual935 effect. Actual b87 compiled receipt/full60/once/1s40/HOLD guards unchanged; next exact D074 package/rights review then one bounded935. FullW/30000UNKNOWN and historical holds preserved. [Current checkpoint](PIV1_PILOT_STATE.md#unsigned-deployment-effects-reviewed-exact-phase935-package-pending--2026-10-30). Earlier entries historical.


**FULL892352BYTE TESTNET BUFFER CONFIRMED — 2026-10-30 / W CONSUMED_COMPLETE / NOT DEPLOYED.**62submittedoriginals finalized/exactreceipts/310000fees/64natives/320000reservations/2proven-normal-unsentretirements; exactfullELF+loader/G0/rent/G0995245000/H249204880/absentPD. Ownedparent+workers actualwait0/allgone; detachedouterOSexitUNKNOWN preserved. ONEofflineauditPASS3.099s/networkDENIED/1859rows/1534files232943406B/64crypto, independentclosurecb0a25bf, prior779+T18 reused. Old20000UNKNOWN+new2×5000=30000 retained, nofee-zero/adoption/Wreentry despiteexpiry19:37:26UTC. Separate935preparedsource2a97/0bf4/8f66 and oldpassinglibrary/owner/19.293shost reused. New59publicobservation813f7c12 confirmsgovernance6/4 andfunding at458596600, Bufferexcluded/no60claim. FirstONEunsigned935scope normalwait1/8.540s/0native/send: RPC rejects15returnedaccounts max14. Failedscope preserved; minimal exact14messageaccounts/derivedSourceabsence proof is under independentreview before a distinctreadonlyqualification, then exactD074package/rightreview; actual935full60freshgate mandatory, no uploadexception. No935native/send yet; no936+/Mainnet/main/economicchange/M4waiver. [Actualcheckpoint](PIV1_PILOT_STATE.md#full-testnet-buffer-confirmed-separate-atomic935-preparation--2026-10-30). Earlier entries historical.

**D082 CONFIRMED — 2026-10-30 / FINAL EXACT BINDING REVIEW PENDING / NOT DEPLOYED.** Newdirectcard8e05approval2210durably freezesT1793381846=17:37:26UTC andexpiry1793389046=19:37:26UTC (20:37:26Warsaw); prep/review/restarts shareit, no timestamprefresh/oldreplyreuse/renewal. ExactD08062send/130native/68futureeligible+old873bridge/310000fees650000reserve+20000UNKNOWN/FULLNodeEVERYguard/D075FINALIZEDonly/1s40/exactsig/atmostonce/original-only/HOLD unchanged. Reuse passingtests/host/source; onlyliteralexpiry/path/hashbindings plusactualpostD082DECISIONSd59e/reply2210 refreshed. Nextauthorized: independentfinalpackage/rightsreview, cleanintegrationcheckpoint, thenONEcoherentuploadwhilevalid. Retained833632/892352bytes/62Writes; no newchainquery/private/native/sign/send at thischeckpoint. FullBuffer/submittedreceipts precede separate935/SquadsD074; no936+/Mainnet/main/economicchange/M4waiver. [Currentcheckpoint](PIV1_PILOT_STATE.md#d082-confirmed-immutable-window-frozen-for-remaining62--2026-10-30). Earlier entries historical.

**D081 CONFIRMED BUT EXPIRED BEFORE ACTIVATION — 2026-10-30 / NO LIVE RIGHTS / NOT DEPLOYED.** Direct14–16UTC approval firstprocessed17:29:12UTC; clicktimeUNKNOWN, no newprivate/native/sign/send/package/grant/rights/once. NEWtimecard8e0511ee proposes ONE immutableT+7200s window: firstdurableNEWcard/directreplyT in30Oct17:30UTC..31Oct17:30UTC, hardstop31Oct19:30UTC, exclusivefsync/readback/noexisting-partialrecordreuse/no rollingrenewal, activate<expiry. Requires explicitnewfounderdecision; D081 cannot supply it. ExactD080counts/fees/reserves/security/identities unchanged; preparedfive-test/fullNodehost/source evidence reused, no tests/code/framework/RPC rerun. Retained833632/892352bytes,62Writes; original873UNKNOWN/all20000reserves/HOLD preserved. Finalnewdecision/bindings/readiness precede coherentupload, fullBuffer/originalreceipts precede separate935/SquadsD074. [Current checkpoint](PIV1_PILOT_STATE.md#d081-accepted-after-fixed-expiry-one-time-anchored-window-proposed--2026-10-30). Earlier entries remain historical.

**RESUMED PREPARATION QUALIFIED — 2026-10-30 / EXACT TIME APPROVAL OPEN / NOT DEPLOYED.** ONE fresh public snapshot independently confirms833632/892352Bufferbytes,62Writes,exactowner/authority/rent/payers/absentProgram; original873 notqueried,UNKNOWN/HOLD/20000reserves unchanged. Five changed methods PASS6.331s; correctedfullNode/mock-effect host PASS86.529s/exit0 after retainedstale-contextfixturefailure; productionguardsunchanged. All132buildsources/acceptedELF match, unchangedproof reused. Conditionalpackageeca05178/binding77a8ecb3/sourceprojection7392 remain NONDISPATCHABLE. Sole founder time card51cb77bb proposes14:00–16:00UTC (15:00–17:00Warsaw), oldexpiredrights unchanged, exact62send/130native/68futureeligible/310000fees650000reserve+20000/FULLNodeEVERYguard/1s/40/HOLD preserved. No grant/rights/once/private/native/send. Final trustedtimeapproval/postdecisionpins/independentreadiness precede effects; fullBuffer/originalreceipts precede separately reviewed935/Squads. [Current checkpoint](PIV1_PILOT_STATE.md#autonomous-resume-prepared-one-fixed-time-decision-remains--2026-10-30). Earlier current/next entries are historical.

**PAUSED — 2026-10-30 / D080 TIME WINDOW EXPIRED / NOT DEPLOYED.** Retained833632/892352 Buffer bytes (93.4%),62 Writes remaining; original873 finality/fees UNKNOWN and all20000reserves/HOLD preserved. W engine/input source reviewed only; four wrappers unreviewed, no changed tests/host trial or live package/rights. No new RPC/private/native/sign/send during pause closure; no transaction writer observed. Fixed08:37:14UTC (09:37:14 Europe/Warsaw) is expired, never extended by pause. Resume bounded source review/qualification; resolve exact time authority before effects, then finite independent package review. Full Buffer and original receipts precede separately reviewed935/Squads. [Canonical pause](PIV1_PILOT_STATE.md#user-requested-pause-confirmed--2026-10-30), receipt`6ced22c2`. Earlier current/next statements retain historical scope.

**D080 CONFIRMED (2026-10-30): founder accepts ONE remaining62 upload scope/old873 bridge from reviewed card at8ebbfe8; exact implementation/readiness still OPEN.** New62send/130native/initial873+<=68future typed normal-unsent retirements/310000fee650000reserve+old20000UNKNOWN/floor994885000; fixed08:37:14UTC/globalwall<=7200s, no automatic renewal. FULLNode contents EVERYguard/noD076/D079 exception; exact D077/D078 normal-no-send/actualexit/expiry/fullstate only, D075 onlyFINALIZED history,1s/40/atmostonce/original-onlyreceipts/HOLD preserved. New W source preparation uses existing artifact/signing/identities; no newgrant/private/native/send/935effect. T consumed0retirement/HOLD and interrupted clean-only U draft unchanged. [Current checkpoint](PIV1_PILOT_STATE.md#d080-remaining62-policy-confirmed-exact-execution-preparation--2026-10-30); [confirmed policy](PIV1_DECISIONS.md#d-080--confirmed--original873-bridge-and-one-coherent-remaining62-upload-scope). No per-Write reapproval; future exact package/review required. M4 OPEN_UNWAIVED; M5 NOT_READY/NOT_DEPLOYED.

**Strict80 actual lifetime HOLD (2026-10-30): scope CONSUMED;18 new Writes admitted/90000knownfees,19native/18send/0retirements, prefix833632 and62Writes remain.** Phase873 has a complete signed original/durableintent but normal before-send18<40; no send frame. Parent/worker exit1, actual outer-owned wait1/no timeout/cleanup uncertainty, all processes gone. Original873 finality/fee UNKNOWN; its5000reserve stays separate from old15000 (total20000). No T reentry/renewal/replacement or U clean-draft activation; exact D077/D078 authority assessment confirms a missing explicit security decision. One original873 public six-method observation (5.485s/wait0) and offline18receipt/19original audit (3.342s/networkdenied/wait0) PASS; independent actual review`a13ed19d`. Fresh finalized458397998 confirms833632ELFbytes+58720zeros/exactpayers; originalhashfalse/height409829046, statusnull/missingreceipt, finality/feeUNKNOWN. A new same-offset signature requires one explicit security decision: D077 applies Within-that-new-scope, D078 names old76, D079 ONEscope is consumed, T permits0retirements. See the OPEN remaining62 card in the authorization register; no newwrite until founderpolicy plus exact implementation/package review. All old Holds/rights and D076/D079 consumed boundaries preserved; no launcher optimization, unchanged test rerun,935/936+/Mainnet/main/economic operation. [Current actual checkpoint](PIV1_PILOT_STATE.md#strict80-actual-lifetime-hold-original873-observation-complete--2026-10-30). M4 OPEN_UNWAIVED; M5 NOT_READY/NOT_DEPLOYED.

**Current2026-10-30:816424-byte prefix CONFIRMED /80Writes remain /D-079 scope CONSUMED HOLD /NOT DEPLOYED.** Retained audit proves161 S receipts,162 original signatures/sends; one separate original854 public observation proves its finalizedSUCCESS/exactwire/fee5000, making162successful S Writes/810000fees. Full current Buffer/loader/G0/rent matches816424ELFbytes+75928zeros; G0995645000/H249204880, Program/Data absent. Byte matching and transaction finality/fees are separate proofs. Old15000UNKNOWN and all consumed originals/HOLD/rights remain unchanged. D-079's ONE Node-timing exception is consumed: prepare a DISTINCT strict80native/80send/0retirement D-074/D-075 tail with FULLNodebytes EVERYguard,400000fees/reservations,old15000/floor995230000>=994885000, original06:37:14UTC ceiling and cumulative resources. Exact implementation/qualification/package/new rights remain OPEN; no new effect yet. Dedicated935 component/test/dependency/profile-metadata preparation is reused, while actual fullBuffer/full60/unsignedCPI/readiness remains OPEN. [Current actual checkpoint](PIV1_PILOT_STATE.md#d-079-actual-stop-original854-resolved-and-strict80-tail--2026-10-30). M4 OPEN_UNWAIVED; M5 NOT_READY/NOT_DEPLOYED. Older entries retain historical scope.

**Current2026-10-30: D-078 operation cleanly paused,617 originals finalized/prefix661552,242Writes remain; old rights CONSUMED.** Parent OS/lost outer wait remainsUNKNOWN; independently reviewed source-bound actual workerwait0/terminal proof establishes clean operation closure, without a fabricated old receipt. Founder-confirmed D-079 permits ONLY remaining-upload Node-content audits before EACH original and after durable FINALIZED and before cursor/result exposure, with secure metadata between and explicit possible post-send detection; fixed successor expiry06:37:14UTC/1793342234. Derived residual limits242sends/311native/69retirements,1210000fees/1555000reservations, old15000UNKNOWN/floor994885000 and original cumulative financial/resource caps remain. Exact enabled source/tests/full-guard trial/package/readiness/new distinctD-074/D-079rights are still required; no successor effect yet. Endpoint892352byteequality then separately reviewed935 with NO timing exception. [Canonical current checkpoint](PIV1_PILOT_STATE.md#d-078-clean-operational-pause-and-approved-d-079-successor--2026-10-30). M4 OPEN_UNWAIVED; M5 NOT_READY/NOT_DEPLOYED. Earlier entries retain their historical scopes.

**Current D-078 implementation (2026-10-29): targeted host implementation and independent source/wrapper review complete.** Exact committed package, ONE real-guard/mock-effects refresh trial and final activation review remain before the coherent859-send maximum continuation.1s/40/originalexpiry1793331434/cumulativecaps/old15000reserves/consumedHOLDs preserved; no new effects yet. [Current checkpoint](PIV1_PILOT_STATE.md#d-078-freshness-continuation-implemented--2026-10-29).

**D-078 CONFIRMED (2026-10-29): targeted normal-before-send freshness correction/legacy76 bridge and exact remaining859send/928native/69retirement package in preparation. Original expiry1793331434,1s/40/cumulative caps/oldHOLDs preserved. No new effects yet; M4 OPEN_UNWAIVED/M5 NOT_READY. [Canonical checkpoint](PIV1_PILOT_STATE.md#d-078-freshness-continuation-implemented--2026-10-29).**

**Current actual result (2026-10-29):4newWrites finalized/prefix71700; phase76 normal1s-sample-age HOLD before send, scopeCONSUMED. No D-077 lifetime retirement applies; original76finality/feeUNKNOWN,15000allunresolvedreserves. One exact read-only observation confirms prefix/hash expiry but not non-inclusion/fees. New security clarification is OPEN; no new code/tests/effects or bootstrap. [Canonical checkpoint](PIV1_PILOT_STATE.md#d-077-remaining-upload-actual-result--2026-10-29). M4 OPEN_UNWAIVED; M5 NOT_READY/NOT_DEPLOYED.**

**Current D-077 implementation (2026-10-29): host tests/review complete; exact current package, real-guard host gate and independent activation review precede the coherent863-send maximum upload from67876. Retired/unfinalized evidence stays fresh; actual normal process exit is mandatory. No active grant or new write yet. [Canonical checkpoint](PIV1_PILOT_STATE.md#proven-unsent-retirement-implemented--2026-10-29).**

**Current founder decision (2026-10-29): D-077 CONFIRMED for provably unsent expired upload originals.** Exact card at`a254719` is accepted: preserve all old originals/HOLD/reserves; permit a distinct remaining67876→892352 scope with863 sends/933 native attempts/70 further proven-unsent retirements, actualfee4315000/conservativereservations4665000 plus phase72/AU5000+5000. Any possibly submitted/platform/durability/unknown callback case stays HOLD. All retired/unfinalized sidecars remain fresh; D-075 finalized-history and D-076 two-operation boundaries unchanged. One bounded writer, targeted changed-behavior validation and independent implementation/package review precede effects; no per-Write approval. [Current checkpoint](PIV1_PILOT_STATE.md#proven-unsent-retirement-implemented--2026-10-29). **M4 OPEN_UNWAIVED; M5 NOT READY / NOT DEPLOYED.**

**Current actual continuation (2026-10-29):70 additional Writes CONFIRMED / offset67876 of892352 / normal phase72 lifetime HOLD / scope CONSUMED / NOT DEPLOYED.** One independently reviewed D-074/D-075 package`9c90d921` runs once2004.849s;70 finalized exact receipts/readbacks,350000confirmedfees,71native/70send. Phase72 has signed original+durable intent but before-send33<40; no send callback/ACK/receipt for it. Preserve its5000 reservation and separate oldAU UNKNOWN5000, all raw history/rights and fixed NO_REENTRY. No resign/resend/replacement/adoption or per-Write reapproval. One separately reviewed original-only public observation now confirms current prefix67876/same payers/absent Program, expired blockhash andnullstatus/missingtransaction result: original finality/fees remains UNKNOWN despite bytes/expiry. Independent actual review confirms preservation; the explicit pending/HOLD replacement ban requires one founder security clarification for proven-unsent expired attempts, with a concrete bounded proposal in the authorization card. No routine per-Write approval, same-offset fresh signature, automatic replacement or live trigger. No code/test/build/model/dependency change after the run; existing evidence reused. Full Buffer and exact phase935 deployment remain OPEN; D-076 is not extended. [Actual evidence and limits](PIV1_PILOT_STATE.md#remaining-elf-upload-actual-bounded-run--2026-10-29). **M4 OPEN_UNWAIVED; M5 NOT READY.**

**Current preactivation correction (2026-10-29): status-first original-only observation, strict final receipt/readback unchanged.** Retained actual first-Write evidence showed premature getTransaction omitted its result while status was unknown. Source`7223fc2e` now polls only status within8/30s/min1s, then one combined exact receipt/readback batch within the same deadline. Eight changed methods PASS14.742s+0.777s/network denied; prior unchanged control evidence reused. D-075 source/current/anchor/40/1s/durable-original/HOLD and D-076 boundaries unchanged. Old78e/45e proposals remain unactivated; exact replacement package/driver review still OPEN. [Current checkpoint](PIV1_PILOT_STATE.md#remaining-elf-upload-continuation-prepared--2026-10-29).

**Current status (2026-10-29): D-074/D-075 remaining-upload IMPLEMENTATION CONFIRMED / EXACT LIVE PACKAGE OPEN / NOT READY / NOT DEPLOYED.** Dedicated resumable933-Write path covers offset956→892352, maximum4665000fee/no newrent/funding, same Buffer/G0/ELF; D-076 is not extended. Full source/current/rawchain/anchor/callback/durability guards and D-075 closed-sidecar audits,40-height/1s/exact originals/UNKNOWN/HOLD remain.16 focused methods and independent review pass; real strict-guard/mock-effect gate sample ages0.455/0.428s, not live qualification. Clean-boundary-only resume; global8h/8GiB proposed. Next freeze/review exact package/launcher then bounded upload; full equality precedes separate phase935 review. [Current evidence](PIV1_PILOT_STATE.md#remaining-elf-upload-continuation-prepared--2026-10-29). M4 OPEN_UNWAIVED; old holds/consumed scopes preserved.

**Current status (2026-10-29): ORIGINAL FIRST WRITE CONFIRMED FINALIZED / EXACT BUFFER MATCH / NOT READY / NOT DEPLOYED.** One explicitly authorized read-only HTTP200/five-method observation confirms the retained original signature at finalized458170256, exact SEND_INTENT wire and original balance changes, fee5000; separate finalized458173738 full Buffer matches loader/G0/rent/first956ELF+891396zeros. Matching bytes alone are not original-finality/fee proof. Dedicated fees15000/rent4533986360 confirmed; old AU UNKNOWN/possible5000 unchanged. No signing/send/retry/cursor adoption, code/model-setting change, test rerun or deployment. Next prepare/review one distinct limited continuation scope at offset956; D-076 remains only its two-operation client and later controls need separate assessment. [Evidence and limits](PIV1_PILOT_STATE.md#original-first-write-read-only-observation--2026-10-29). **M4 OPEN_UNWAIVED.** Earlier UNKNOWN entries retain historical scope.

**Current status (2026-10-29): D-076 dedicated two-operation trial CONSUMED / BUFFER CREATE CONFIRMED / FIRST WRITE UNKNOWN_HOLD / NOT READY / NOT DEPLOYED.** Exact independently reviewed D-074 package`2da5c7f7` runs once11.261151s:2native/2send, create finalized458170221/full readback458170222, rent4533986360/fee10000lamports. First Write ACK is retained, but its first confirmation returns null status and malformed getTransaction; no finalization/readback admitted, possible5000fee held separately from old AU5000. Actual original→send2.313710/3.651942s and remaining143/137 pass40. No retry/recovery/phase2/bootstrap. Next solely prepare separately scoped read-only observation of that exact original and Buffer; HOLD persists.11 focused tests, real static/package/driver gates and actual public crypto pass; unchanged build/runtime evidence reused. [Exact signatures, costs, evidence and limits](PIV1_PILOT_STATE.md#dedicated-two-operation-actual-trial--2026-10-29). **M4 OPEN_UNWAIVED.** Earlier entries are historical.

**Current status (2026-10-29): D-076 dedicated0/1 HOST IMPLEMENTATION CONFIRMED / EXACT LIVE PACKAGE OPEN / NOT READY / NOT DEPLOYED.** Fixed two-operation executor removes generic947 hot-path orchestration;11 targeted methods PASS/network denied and separate review. Static checks move before each original and to terminal under the explicitly accepted timing policy; current original/intent, dynamic authority/financial/Clock/finalized/context/40 and uncertainty controls remain. Mock timing is not public qualification. Root public458162150 retains absent targets/same balances; no new signing/send. Real static/package/launcher review precedes ONE D-074 trial. [Current evidence](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED.

**Current status (2026-10-29): actual minimal-client trial CONSUMED / STOP32<40 / NOT READY / NOT DEPLOYED.** Reviewed distinct D-074/D-075 package07a7f4b0 executes once40.203s/native1.653s/two exact verified signatures;6HTTP200/26readonly but original147/112/83/57/32 fails before intent/send. Zero transaction fees/rent/Buffer/Write/deployment; finalized458151662 confirms unchanged payers/three absent accounts. No recovery/retry/new packet. Root4 changed-driver groups/public crypto pass; unchanged6client/core/build/runtime evidence reused, no rebuild. Stop patching this route; one assessed next recommendation is an existing-SDK fixed0..1 executor outside generic947 orchestration, with every fresh40/source/raw/durability/HOLD guarantee preserved and separately reviewed before a future distinct package. No implementation/waiver follows. [Actual evidence and limits](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED.**

**Current status (2026-10-29): minimal existing-SDK0..1 client HOST PREPARATION PASS / actual lifetime OPEN / NOT DEPLOYED / NOT READY.** Dedicated private two-phase entry prepares static messages/manifest before original capture and retains fresh complete source/input checks, original native/TLS/current40/Journal/D-075/once/HOLD gates. Root6/6 targeted methods PASS,142.732s unit/network denied, separate source/test review; actual worker CHECK/public historical crypto are exercised, lifecycle native/TLS/signed VERIFY are mocked. No speedup or live40 proof, new executable package/grant or actual RPC/sign/send/funds/deployment. Next complete/review/bind one distinct exact D-0740..1 package before its actual limited trial; consumed7597 and historical UNKNOWN/HOLD stay immutable. [Current evidence and next step](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED.** Earlier entries retain historical scope.

**Current status (2026-10-29): bounded actual trial CONSUMED / NOT READY / NOT DEPLOYED.** Exact reviewed D-074/D-075 create/first-Write/readback package7597e695 executes once39.518s and stops on original27<40 before intent/send. Native returns in1.966s/two independently verified signatures; all6HTTP/26readonly succeed. No Buffer/Write/readback/fee/rent/deployment or authority effect; last finalized458003003 confirms payers unchanged/Program+ProgramData+Buffer absent. Durable driver component integration is completed for this attempted scope; real lifetime is the single failed gate. Do not demand full-startup/validator performance for a smaller safe trial, rerun consumed scope or continue speculative micro-optimizations. One bounded CLI4.2.0/SDK1.98.4 assessment recommends a minimal pinned-SDK exact-original client, not stockCLI whole-upload substitution; implementation/equivalence review/distinct exact D-074 binding remain open. [Actual evidence and recommendation](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED.**

**Current status (2026-10-29): D-075 HOST COMPONENT CONFIRMED / NOT READY / NOT DEPLOYED.** Bounded locked Buffer0..934 continuation and exact-acknowledged same-original confirmation pass15 actual targeted host methods and separate source review. Full before-EACH-original and pre+post-RESULT historical audits plus all current/raw/source/anchor/dynamic gates/default full reopen remain. The exact disclosed old-sidecar detection timing exception only is implemented. Public finalized point05:19UTC/slot457983505 finds Program/ProgramData/Buffer absent. Existing ELF/all132 program build sources match; no rebuild or M4 waiver. Remaining release blocker: qualify durable capture/STOP/HOLD driver integration, actual original lifetime and late/full-upload resources, then independently review/bind the exact distinct D-074 live package. Generator yields are not crash durable; no signing/send/funds/deployment occurred. [Checkpoint](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED.**

**Current status (2026-10-29): D-075 policy CONFIRMED / NOT DEPLOYED / NOT READY.** The founder accepts only the exact delayed detection of old finalized Buffer-sidecar corruption during a current original window. Full audits before EACH original and before RESULT/cursor, every current-phase/raw-journal/anchor/source/dynamic gate and full reopen remain mandatory. Implementation/testing/review and actual lifetime/full-upload resources/confirmation remain PENDING; no new live package/grant/operation exists. Prior9PASS and mock22.917s plus62.346s synthetic component evidence retain their original scopes. D-074 deployment authority is recorded without routine reapproval, but does not pass technical gates or M4. [Approved scope](PIV1_TESTNET_STARTUP_RELEASE_PLAN.md#proposed-closed-history-audit-boundary--open-founder-security-decision), [checkpoint](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY.**

**Current technical selection (2026-10-29): internal snapshot candidate REJECTED / prior reviewed code retained.** Semantics pass at documented candidate scope; single34.590s mock send and higher869699584B peak show no useful original-lifetime unblock. Source/test restored exactly to reviewed4c9a/b32f; failed/corrected experiment evidence preserved. Existing892352B artifact/all132 build source pins match. Next inspect pure-helper versus actual runtime callgraph before changing any gate; actual-use/callback/durability source/runtime and all security/accounting/freshness controls stay. No new live package/operation; D-074 phase935 authority and consumed histories unchanged. [Checkpoint](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY.**

**Current convergence gate (2026-10-29): D-074 CONFIRMED / host correction PASS / real lifetime OPEN.** New standing authority covers necessary reviewed binary upload/deployment through phase935 and its prescribed governance handover; no routine technical reapproval, no new standalone936..946 execution authority.14 targeted host tests, separate actual review and full mock phase0/reopen pass; mock origin-to-send35.086s gives no material lifetime unblock. Next reduce repeated serialization and qualify a distinct exact source/artifact/state/cost/authority package. No new live package/grant/operation; consumed D073 immutable. Late-upload history growth/full934/947 resources and final readiness remain OPEN. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / no unconditional live trigger.**

**Current native boundary (2026-10-29): G0/H2 control CONFIRMED ONLY; original lifetime OPEN.** The exact approved7d935649 trial produces two offline-verified signatures, then stops34<40 before parent admission/intent/send. No Buffer, fee or rent effect; all5 public RPC calls succeed. Remaining demonstrated blocker is host work between freshness samples, not funding/RPC availability. This outcome grants no new trial/upload/deployment/authority permission and does not qualify post-intent/dispatch/full947. Consumed source/grant/signatures may never be rebound/reused/sent. [Outcome](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current limited transaction package (2026-10-29): PREPARED / INERT / NOT AUTHORIZED.** Package`7d935649` proposes only creating the seeded Buffer, with G0 fee<=10000 and H2 rent4533986360lamports, initial G0 authority and no automatic close/refund. Public60-account/Jito/fee/rent/sufficiency/absence and independent funding-lineage prerequisites pass;4 focused driver checks pass, existing9 tests reused. Private profile/current native/lifetime/actual send/result remain guarded future trial criteria. This bounded trial may HOLD safely and does not authorize full upload/bootstrap/deployment or mark M5 ready. [Exact card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md#proposed-single-buffer-create-trial--separate-authorization-required). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current convergence status (2026-10-29): shorter Buffer path CONFIRMED OFFLINE ONLY.** One private locked Buffer phase reuses existing builders, signer/transport and journal. Full governed replay occurs before original capture; exact committed bytes/sidecars/source/anchor remain freshly checked, and only the new record is reduced before and after durable readback. Fresh authorization/crypto/Clock/accounts/fee/original>=40/once/HOLD/recovery controls stay. No loop or bootstrap935 entry; reopening uses the original full replayer.9 targeted passes; phase0 mock origin-to-send35.498s with no historical semantic replay after origin. This is not actual native/original>=40 or deployment readiness. Remaining concrete blocker: source-bound real signer/lifetime qualification; full startup/resource/authority/funding/final release review stays OPEN. No new live package/grant. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current private account-runtime correction (2026-10-29): CONFIRMED offline component / overall lifetime OPEN.**17 targeted passes and the reused same-body unprofiled lifecycle support private adapter routing with all checks retained; simulated SIGN51.975→41.992s/origin70.097→52.629s. This is no real signer/current-height/dispatch qualification or safe-lifetime guarantee. Remaining local runtime/replay/serialization cost must be addressed before a new live proposal; unchanged D-071 may not retry. Current public state/full947/resources/artifact/authority/funding/final readiness still require their exact scopes. No new live authority or approval request. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current native-lifetime blocker (2026-10-29): OPEN / D-071 CONSUMED.** The exact founder-approved sign-only trial stopped before native:31 remaining heights below40 after38.111s. No G0/H2 signing control or five-checkpoint/lifetime/end-dispatch qualification was established.3HTTP200/11readonly succeeded;23.608s local interval between preparation response and next request is the demonstrated target, with source attribution OPEN. No signatures/send/debits/deployment; no paid-RPC conclusion or guard relaxation follows. Fix that concrete delay before a distinct reviewed future proposal; consumed trial cannot restart. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current blocker: genuine native/original lifetime (2026-10-29): OPEN.** An inert, bounded phase0 G0/H2 signing-only package is prepared for separate exact approval; offline host preparation and timestamped official-RPC60-account checks pass. Success requires two verified signatures with same-original>=40 at every existing sampled checkpoint, then permanent cursor0/HOLD and no send. It cannot establish dispatch/endguard margin, six-native bootstrap, full947/resource sufficiency, candidate deployment selection or final readiness. No paid RPC is required for the observed fixed official-origin60-account path; freshness/availability must be rechecked in any approved run. [Exact scope](PIV1_TESTNET_STARTUP_AUTHORIZATION.md#proposed-g0h2-signing-only-qualification--separate-approval-required); [actual/reused evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current runtime-stream correction (2026-10-29): CONFIRMED offline component only.**24 targeted passes and a same-body profiled comparison support removal of repeated full-runtime assembly with every read/check retained. A separate unprofiled simulated SIGN-to-send sample is 51.975s, not actual native/lifetime qualification. Genuine current/native/original>=40, full startup resources/source/artifact/funding/authority bindings and final independent readiness remain OPEN. No new live scope or old-grant/seed renewal follows. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current startup cost correction (2026-10-28): CONFIRMED offline component only.** Root21 targeted passes and one completed before/after simulation support the bounded private-loader correction; binding and memory defects were fixed and separately reviewed. Direct SIGN-to-send remains 76.464s with profiling and simulated boundaries. The prior memory-limited attempt remains failed; no live original>=40 margin or native/full947/resources/current-state qualification is established. The exact deployment package is still OPEN, consumed grants/seeds remain unusable and source changes require fresh reviewed bindings before exact approval. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current governed lifecycle implementation (2026-10-28): CONFIRMED offline component only.** The distinct journal now uses existing fresh-state/native/original-send/confirmation/recovery functions with fixed replay dispatch and preserved one-shot/HOLD controls. Targeted coverage is 44 corrected-harness passes plus 2 reviewed reused passes; the wall-limited command remains failed. Actual current/native collection, practical original lifetime, complete resources/full947 and final exact-package readiness remain OPEN. Positive simulations grant no authority; prior seeds and consumed D-070 cannot resume under changed source. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current durable funding handoff (2026-10-28): CONFIRMED HOST only.** Actual immutable funding lineage seeds one distinct CREATE_HANDOFF journal and reopens for retained-slot60 verification; all admission flags stay false.38 current methods pass; combined legacy class setup error/3 unexecuted tests remain disclosed. Fresh/native/sign/send/confirmation/recovery integration and six-native/full947/lifetime/resources remain OPEN. The unsupported legacy fixture remains historical, with no demonstrated new release dependency. The new seed is proof-only, no deployment journal or renewed authority. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current funded-route consumer component (2026-10-28): CONFIRMED HOST only.** Independent route/committed funding pair now reach operator prefix/runtime account checks; root33 targeted methods pass. V1 behavior, all false admission flags and whole FUNDING_ONLY controllers remain unchanged. Durable governed-startup handoff, six-native/full947/current lifetime/resources/readiness remain OPEN; historical60 and D-070 funding are retained only at original scopes, never renewed authority. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current account-state component (2026-10-28): CONFIRMED at457851771.** Actual60 supplied bytes and direct-v2 crypto verification pass; Source/H2 match D-070 poststate. FullSnapshot/funding/chain/live admission flags remain false and12x5 observation has no native collector provenance. The missing direct API route is fixed; absent production caller/governed handoff, six-native/full947/current lifetime/resources remain OPEN. D-070 stays consumed; no further live authority. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current funded-v2 account API component (2026-10-28): CONFIRMED HOST support, not readiness.** Independently supplied expected route plus committed receipt/digest reaches existing complete-byte verification; v1/defaults, all admission-false flags and saved-route FUNDING_ONLY control remain unchanged. Root 35 HOST tests pass; no actual current60/funded-v2 handoff/six-native/full947/lifetime/resource qualification. D-070 funding remains historical source-bound fact; old packages/authority cannot be reused under changed sources. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current funding component (2026-10-28): D-070 CONFIRMED / CONSUMED_FINALIZED.** One exact original credits H24,431,889,280 with5,000fee; fresh145/117/108/72/40 and finalized atomic receipt qualify this funding path only. Four records/startupCursor0; generic supplied/offline host admission flags stay false. Actual-funded handoff/funded-v2/six-native/full947 lifetime/resources/readiness remain OPEN; no startup/deployment/further authority follows. D-067–D-069/oldUNKNOWN unchanged. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current outer-guard funding-only proposal (2026-10-28): INERT / NOT_AUTHORIZED.** Fresh owner0600 descriptor/current reviewed public funding point and exact source projections/launcher complete a proposal for ONE timed funding attempt, subject to recorded final review and separate exact approval. Generic continuation is preparation only; no grant/input/auth/run/attempt/controller/activation now, descriptor intentionally present. Full original>=40/postcommit/dispatch/native/full947 remain OPEN despite local component savings. D-067/D-068/D-069 consumed. [Card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md), [evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current outer-pin correction (2026-10-28): CONFIRMED component, new package INERT.** Root8 public-AST methods/one49-call public-pin sample pass with unchanged fresh guards and higher memory.89.181757% descriptive component reduction proves neither full authorization/signed original>=40/postcommit/dispatch nor whole-path resources/readiness. Production20HOST/6AST evidence reused unchanged scope; no new live card/grant/descriptor/attempt/activation. D-067/D-068/D-069 consumed. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current D-069 outcome (2026-10-28): CONSUMED / STOP_HOLD.** One approved attempt confirms only its new exact-message Source signature, then normal original34<40 refusal before durable intent/send; no transfer/transaction fee or recovery. Active472b/563c sources0400/inert copies preserved. Remaining outer fresh-source/auth cost is measured; full original>=40/preintent/postcommit/dispatch/funded-v2/native/full947 stays OPEN. No retry/new card/grant now; D-067/D-068 unchanged. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current composed funding-only proposal (2026-10-28): INERT / NOT_AUTHORIZED.** New current-source package/private pregrant descriptor/reviewed state and exact bounded launcher prepare ONE actual timed funding qualification attempt, subject to recorded final review and separate exact approval. Full current original>=40/postcommit/dispatch/result remains OPEN; D-06819<40/component-only saving is no guarantee. No grant/input/auth/run/attempt/controller or activation/sign/send now; descriptor intentionally present. D-067/D-068 consumed. [Card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md), [evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current local runtime-byte correction (2026-10-28): CONFIRMED component, NOT readiness.** Root20 targeted HOST methods and one descriptive source-only A/B sample validate full fresh-byte checks with lower sampled guard-loop cost/higher memory. Every source/auth/current/crypto/original>=40/durability/once/HOLD boundary remains; outer authorization is unchanged. Current-source complete composed lifetime/dispatch/funded/native/full947 remain OPEN. D-067/D-068 consumed; no new card/grant/live operation. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current D-068 result (2026-10-28): CONSUMED / STOP_HOLD.** New exact-message Source signing control is confirmed; normal original19<40 refusal precedes durable intent/send, no transfer/fee or recovery. Active approved sources remain0400 with inert copies preserved. Full signed lifetime/dispatch/funded-v2/native/full947 remain OPEN. Next target measured local source/auth guard workload with every check retained; no retry/new card/grant. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current funding-only proposal (2026-10-28): INERT / NOT_AUTHORIZED.** New private pregrant bindings and one reviewed historical Source/H2/Clock point complete the proposal's state/arithmetic evidence; corrected source copies are preserved. This single funding qualification/transfer proposal is READY_FOR_SEPARATE_FUNDING_ONLY_APPROVAL, subject to the final review status recorded in operator `m5CurrentSourceFundingOperativeBindings.review` and separate exact founder approval before activation/sign/send. No new grant/input/attempt, genuine original>=40/control/funded-v2/native/full947 qualification or M4 waiver follows. [Card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md), [evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current outer-path preparation (2026-10-28): INERT / NOT_AUTHORIZED.** The fresh current-source package with bounded parent terminal stage diagnostics passes6 public AST component groups, preserving raw evidence and all guards. No new descriptor/card/grant exists in this scope; no activation/sign/send or genuine stage/lifetime/control/native/funded-v2 qualification follows. Fresh pregrant route/source bindings, reviewed exact package and separate approval remain required; consumed D-067 stays unchanged. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current funding-read preparation (2026-10-28):**15 targeted HOST tests validate the private-Python setup change with retained three full runtime/source guards/default helper/response capture; setup failures may retain request-only false evidence before HTTP. No benchmark, future margin or genuine composed signed-original lifetime/dispatch/funding readiness follows. Consumed D-067 remains immutable; no new recipe/card/grant/live action. Remaining qualification and separate exact approval are still required. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current local signed-path preparation (2026-10-28):** measured duplicate source-factory runtime validation is coalesced into its mandatory final full gate; default helper pins/repo/rules and every later fresh guard remain unchanged, no cache. Root18/18 targeted tests pass; distinct once-run public local A/B compositions confirm pins12→10, prepared public semantics unchanged, not private requestId/domain rederivation or full47s attribution. This proves neither genuine original>=40 dispatch, funded-v2/native/full947 nor readiness. D-067 remains consumed with no rebinding/retry/new card/grant/live action. Remaining blocker is the genuine composed signed-original lifecycle. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current funding result (2026-10-28): AUTHORIZED ONCE, now CONSUMED / STOP_HOLD.** Exact-message Source signing control is confirmed by real signature plus independent root/reviewer public crypto checks; this does not qualify six-backend native control or funding. One47.029978017s normal refusal follows fiveHTTP200/21readonly methods: original last409223682, final9<40 despite validtrue. Final account/Clock rows are unadmitted; only CREATE/PREPARE_FUNDING exist, no durable intent/send/transfer/transaction fee/deployment. Signed original retained never adopted/sent; absent intent makes recovery inapplicable. Whole signed original-lifetime/pre-intent/dispatch and funded-v2 remain OPEN; no new card/grant/retry now. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current operative funding package (2026-10-28): INERT / NOT_AUTHORIZED.** The private route descriptor is now established before approval and binds exact projected active parent/child hashes, saved reader/scope/origin; the small exact activation delta remains unapplied. Nine root public-only actual AST guard groups pass; unchanged production/test and normalized child evidence are reused at their recorded scopes. One separate descriptor-bound genesis+MCA3 point confirms Source238,763,968,087/H2 exact151,301,960 and the existing Clock rule at457767925; it admits no future transaction, fee quote, release budget or control. The [prospective funding-only card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md) is NOT_AUTHORIZED, pending separate exact approval/review; no grant/input/attempt/activation/sign/send exists. Signed-v2/funding/native/full947/full-lifetime and Source control remain OPEN. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current source preparation (2026-10-27):** explicit v2 saved-route provenance is durably bound through the funding-only controller; legacy v1/default/public behavior stays closed/unchanged. Root42-predecessor/12-corrected host gates and public-only child component pass, not54 final-source tests or signed funding. Parent/child are physically inert, actual origin commitment/bindings and activation/card remain OPEN; no Source control/full60/native/full947/lifetime/performance readiness. Earlier32.9s693-source segment is historical. [Evidence and review](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current unsigned boundary (2026-10-27):** one saved-endpoint observation passes the full composed cutoff through public-input durability, both current checks and final pre-child guard, with only CREATE/PREPARE_FUNDING and zero signatures. Four HTTP200/16 reads prove this historical unsigned segment only; last sampled73 heights are no postguard/future guarantee. NOT_TLS helper labels and production default stay unchanged. Sensitive signer/intent/send/recovery, full60/full947/control and exact live-card qualification remain OPEN. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current Clock point evidence (2026-10-27):** the saved-endpoint single MCA confirms Clock identity/availability at457372717 after a separate official429; existing rule passes. No release default changed, and point availability/tiny-lookup timing establishes no full60/current-budget/funding/control/full-prefix/original-lifetime readiness or paid-tier requirement. Next complete coherent transport/package and genuine sensitive-boundary qualification; consumed scopes stay consumed. [Evidence/review](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current read-only qualification (2026-10-27):** A's directory-mode refusal is preserved; distinct B verifies root0700 setup but rejects an official null Clock response during preparation. B's raw values are unadmitted; neither observation reaches the final pre-child guard or qualifies the genuine prefix. Required-Clock public availability/coherence is the next blocker, with no paid-RPC/chain-absence inference. Both namespaces and funding A/B/C stay consumed; no new card/grant/sensitive action. [Evidence/review](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current preparation (2026-10-27):** the distinct inert parent draft integrates reviewed streaming; one root public-only four-check gate passes, with full PINS correctly refusing its absent child. Production/C and consumed A/B/C scopes remain unchanged. No operational runner/card/grant, activation or full-path/lifetime/native/funded readiness follows. [Evidence and review status](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current pin-cost result (2026-10-27):** one public-only offline ABBA sample observes direct mean 0.371→0.249s/group mean 0.872→0.743s with unchanged source guards and 3 filesystem refusals. Fragment retained for next bounded integration decision only, not applied to C/production or evidence of fullparent/original40 readiness. No new runner/card/grant/RPC/private/sign/send; A/B/C stay consumed. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current C result (2026-10-27): CONSUMED/HOLD.** D-065 covers one attempt only ; 139→91→26 original heights miss unchanged 40 before child. No key/signature/funding intent/send/funds; later refused raw accounts/Clock not admitted. Normal guard refusal, no platform rejection or provider/performance attribution. A/B/C cannot be retried/adopted; no D/card/grant. Remaining blocker is the complete composed sensitive lifecycle with >=40 each boundary, not a bare-prefix benchmark. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current C card (2026-10-27): NOT_AUTHORIZED — final review in operator evidence.** Distinct current-source funding-only recipe preserves all 40/current/source/auth/raw/durability/once/HOLD checks; it proposes no startup/deployment. Historical public funds/quote and 15s bare prefix prove neither full parent lifetime nor present key control. Corrected public-only gate passes 5/5; final card review status is operator m5SourceFundingCQualification.review; no new RPC/grant/private/sign/send. A/B remain consumed. [Exact card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current sample (2026-10-27):** independently reviewed unsigned current-source root 15.021s/callback 1.163s/residual 13.858s is descriptive wall time, not causal saving or future signed>=40 qualification; 121 heights was sample-only. Prior 17 offline PASS reused unchanged, no rerun. A/B stay consumed; no Source input/key/sign/send/C/card/grant. Advance remaining durability/signer boundaries under exact future authority rather than repeat timing absent a defect. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current replay dependency (2026-10-27):** narrow exact CREATE[/PREPARE_FUNDING] replay-local verified-module reuse passes 17/17 offline methods (4 new / 13 existing). Independent source/raw/replay/durability/callback/original>=40/once/HOLD guards remain; funded/runtime paths unchanged. Prior 3 HTTP unsigned timing binds old d845 source only; no measured saving/full funded/native/current-lifetime qualification. A/B remain consumed and their source-pinned recipes immutable; no new C/card/grant. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current local-cost finding (2026-10-27):** four public-only source/manifest component checks pass once under network denial; hashing dominates their measured self-time. No avoidable defect/guard-preserving source optimization is demonstrated, and no patch is made. This is not B elapsed-time attribution or future original>=40/funded/native/controller qualification. Next capture cumulative local/HTTP durations at existing boundaries without framework/guard weakening. A/B remain consumed; no new grant/card or live operation. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current funding gate (2026-10-27): B CONSUMED/HOLD, no funded qualification.** D-064 covers one invocation only. Original sampled margin 143→89→12 breaches unchanged 40 before child, despite valid=true. No Source key/signature/intent/send/funds; no platform rejection. A/B grants are consumed, not reusable. Whole original-lifetime critical-path attribution/improvement remains the next blocker; no C card or new execution request. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current funding gate (2026-10-27): A CONSUMED_HOLD; B REVIEWED_AWAITING_EXPLICIT_FOUNDER_AUTHORIZATION.** D-063 covered only the one A invocation; timeout124 before controller creation qualifies no control/funding/native path. B is a distinct minimal linear-reader correction, with 3 public-reader checks passing and unchanged exact funding/current/crypto/once/HOLD guards. Historical public balance/quote/Clock evidence is not current dispatch admission. A cannot be retried/adopted; B requires separate completed review and fresh exact approval. [Card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current limited funding-only request ready for presentation (2026-10-27):** independent GO_FOR_EXACT_FOUNDER_AUTH_REQUEST follows one official 2 HTTP / 6 read unsigned snapshot. Source/H2 and fee sufficiency are point evidence only; 146 sampled heights do not qualify a future dispatch. The [complete card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md) awaits exact approval for one 4,431,889,280-lamport credit plus fee<=10,000, not startup/deployment. After approval only one fresh original may be captured under expiry once=approvalUnix+1800, unchanged current/crypto/once/HOLD/recovery guards. No actual Source control/sign/funding/full947 readiness is inferred. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current Source funding-only qualification proposal (2026-10-27):** recovered completed D-041 selector/tool evidence closes signing-route preparation, not current control. External exact-original child and existing-operator parent are prepared; six child public-only checks pass, no parent/funded/native admission. Proposed credit4,431,889,280 plus fee<=10,000 is unapproved; fixed H2 bank anchor and D-051 variable-Source/exact-debit guards remain. Next current public state and final independent funding-only readiness before an exact new grant. No Loader0/947/ALT/native-profile/deploy/artifact-selection extension. [Open card and evidence](PIV1_TESTNET_STARTUP_AUTHORIZATION.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current signing-reservation input preparation (2026-10-27):** exact {authorizationRawBase64,authorizationSha256} shorthand validates the existing v2 declaration first, captures one fixed5-read current frame, and feeds the unchanged3field attempt/storage/replay/native guards. Auth/source/raw/sidecar/orphan/Clock/quote/original>=40 checks and late false/TLS evidence remain; public live activation is closed. Root17/17 host methods pass over CREATE-only/synthetic prepared/NOT_TLS components, not funded reservation/defaultTLS/profile/native/full947 qualification. No further source-entry blocker was demonstrated; genuine funded/native/submission/original-only recovery, complete lifetime/resources/control, founder candidate selection/live card remain OPEN. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current phase input capture preparation (2026-10-27):** exact {feeCapLamports} shorthand derives the replayed next packet under a canonical positive explicit cap. Prefix uses two batches (original hash→exact PRE60/10); runtime uses three (PRE60→hash→quote), with raw937Clock construction independently rebuilt by the unchanged full verifier and later frozen binding/945ALT retained. Source/raw/sidecar/orphan and normal durable guards remain. Root15/15 host methods pass, not funded/defaultTLS/native/full947 or lifetime/resource/control qualification. Next acquire exact current proof for SIGN_PHASE_ATTEMPT after authorization validation and before reservation; no invocation activation. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current Source funding path preparation (2026-10-27):** D-051 uses scoped transaction-bank Source PRE with exact amount+fee debit, without freezing the old shared-wallet sample; H2 baseline/absolute credit and receipt guards remain. Private same-new prepared FUNDING_INTENT now composes real crypto, fresh original quote/Source/H2/Clock/hash>=40 before/after durability, one send and original recovery. Same-call inclusion/postClock cannot regress below the last current sample. Root17/17 host methods pass; no actual signed/funded/send/TLS/native/full947 qualification. Public routes remain closed; next default PREPARE_PHASE input acquisition. [Exact scope](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current funding input acquisition (2026-10-27):** explicit-cap PREPARE_FUNDING shorthand now derives two fixed-origin readonly batches and feeds the unchanged unsigned/durable verifier. Root18/18 host methods pass. One separate default public run records CREATE/PREPARE_FUNDING only,215B/one zero signature, quote5000/cap10000 technical and145 remaining heights at sample; no funding/native/control/dispatch qualification or fresh-after-fsync proof. The packet is historical, not future live input. Next private same-new prepared FUNDING_INTENT submission keeps Source external, fresh sufficiency/exact debit and original-only HOLD/recovery; separate exact grant required. [Actual evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current phase transport preparation (2026-10-26):** private same-fresh prepared/auth-bound PHASE_INTENT supports exactly one send; default PHASE_RESULT captures only the original finalized status/transaction and dependent POST state. UNKNOWN/error stays HOLD, no polling/retry/replacement. Fresh original >=40-height/auth/state checks precede dispatch; readonly recovery adds no expiry sending gate. Root19/19 host methods pass; unsigned945v0 raw-constructor scope is not actual funded/full-oracle/TLS/send success. Next current PREPARE_FUNDING acquisition retains explicit cap/Source separation. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current candidate native callback preparation (2026-10-26):** private fresh SIGN_PHASE_ATTEMPT can consume one lexical continuation armed only by its own durable record. Reopened reservations cannot invoke; default fresh/auth/source/raw guards bracket the unchanged signer callback and original-response import. Literal stdout/partial evidence is ephemeral, not crash-durable. Root18/18 host methods pass; fake-runner success and real refusal components qualify no funded/native/TLS/control/lifetime positive. Public native overrides remain disabled. Next prepare exact original phase submission/confirmation/recovery with fixed transport and durable HOLD protections. [Actual scope](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current original funding recovery (2026-10-26):** FUNDING_RESULT data=None derives only the prepared original intent, verifies real signatures before network, then prepares fixed-origin genesis, original status/transaction and inclusion-floor Source/H2/Clock reads. UNKNOWN/failure retains HOLD; original recovery needs no replacement hash or fresh sending lifetime. Root14/14 host methods pass; raw builder positives are injected NOT_TLS, not actual default TLS/funded admission. Historical six-call cost/profile cannot qualify new code or full947 lifetime. Next connect the guarded native signer callback to the retained reservation with exact auth/freshness/durability/original-only recovery; preparation only, Source external, separate exact grant before activation. [Evidence](PIV1_PILOT_STATE.md). **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current signer freshness boundary (2026-10-26):** actual controller now composes default captures after signing-reservation durability and around original-response import, preserving auth/source/raw/sidecar/frozen-state/HOLD guards. Root15/15 targeted host methods pass, with injected NOT_TLS/private CREATE components only; no funded/native/TLS-positive or full-path timing qualification. Measure complete operate/replay/durability/fresh-guard cost against the original >=40-height requirement at dispatch, then qualify actual native signer/submission/confirmation/original-only recovery and funding/resources/control before founder candidate selection/live card. [Evidence and limits](PIV1_PILOT_STATE.md). No RPC/sensitive operation/new live authority; M4 OPEN_UNWAIVED, M5 NOT READY / NO LIVE TRIGGER.

**Current bounded Clock progress (2026-10-26):** one official3HTTP/12-read observation confirms +118 slots/+106 contextless heights/+47 Clock seconds; second originalhash is valid with148 sampled remaining heights. This is no dispatch/current-funding/native qualification. UTC lag is diagnostic, not an accepted violation/new STOP; no paid RPC or extra Clock-only gate is established. Next: actual fresh checks after durability/native callbacks and measured complete replay/original lifetime, original-only recovery/funding/control/founder card. [Evidence and scope](PIV1_PILOT_STATE.md). No production/test changes; prior16 exact host-method scope/maps reused. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current real public callback (2026-10-26):** existing readonly current check now captures one fixed-origin response. Actual1HTTP200/5results/60accounts at457071303; oldhash invalid/fee null refused, raw retained. Clock12:28:49 versus observation22:09:17UTC leaves~9h40m lag; progression since old sample does not prove present freshness. No new UTC policy, paid-provider remedy or Quicknode capability inferred. Root16 distinct host methods pass across15 unchanged initial passes and one corrected test; first16-run error retained. Next resolve Clock/progress and integrate actual post-durability/native callbacks/lifetime/recovery/funding/control. [Evidence/limits](PIV1_PILOT_STATE.md). No signing/deployment; M4 OPEN_UNWAIVED, M5 NOT READY / NO LIVE TRIGGER.

**Current execution PRE correction (2026-10-26):** result bank/token checks now use raw accounts derived only from the original retained sign proof, avoiding stale-preparation refusal of allowed Jito evolution. Additional current inclusion/POST Clock and newly written proposal timestamp floors preserve original economic Clock/binding/windows. Root14/14 targeted host methods pass; no funded/full RESULT/native/TLS qualification. No new action/record/slot/caps. Next actual authenticated callback/native/recovery composition and measured replay/lifetime, then current state/resources/funding/control/founder card. [Evidence/limits](PIV1_PILOT_STATE.md). No new RPC or sensitive operation; M4 OPEN_UNWAIVED, M5 NOT READY / NO LIVE TRIGGER.

**Current signer boundary (2026-10-26):** one namespace-scoped offline signing reservation binds the existing request/auth contract and raw current proof; only its original response reaches real crypto. Corrected6/6 new methods plus5 unchanged initial passes give11 distinct passing methods; initial9PASS/1FAIL/1ERROR remains retained. Funded attempt/native/fresh callback/execution PRE and whole-prefix lifetime remain unqualified. Next authenticated callback/native/recovery composition and measured replay cost, then current state/resources/funding/control/founder card. [Evidence/limits](PIV1_PILOT_STATE.md). No new RPC or sensitive operation; M4 OPEN_UNWAIVED, M5 NOT READY / NO LIVE TRIGGER.

**Current read-only freshness check (2026-10-26):** VERIFY_CURRENT_PHASE checks supplied full60/10 accounts, independent Clock and exact original message/fee/hash/lifetime without rebinding937 or refreshing bank/token execution PRE. Root10/10 targeted host methods pass; funded/native admission remains unqualified. One public read failed HTTP503 (1HTTP/3requests/0valid replies); current state stays OPEN, with no paid-provider remedy inferred. Next authenticated callback/native original-attempt integration, then lifetime/resources/funding/control and final founder card. [Evidence and limits](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current startup unsigned preparation (2026-10-26):** existing candidate operate now retains next-phase allzero preparation through unchanged full PRE verifiers, once937Clock binding and compact requestId/exact-signed-wire consumption before real checker admission. Raw evidence is stored once; old raw intents cannot upgrade. Root13/13 targeted host methods pass, but funded PREPARE/readback, signed consumption/native acceptance/full947/lifetime positives remain unqualified. No native signing attempt/authorization or live path. Next connect exact native authorization/durable original-attempt admission, then fresh callback barriers and submission/confirmation/original-only recovery/cost before the founder release card. Existing caps/HOLD/authorities remain; Source is outside backend signers. [Evidence and limits](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current unsigned funding preparation (2026-10-26):** one immutable PREPARE_FUNDING record now binds the exact zero-signature Source packet and supplied raw hash/fee/lifetime/accounts/Clock before original intent. Prepared consumption permits only matching requestId/wire and real signature verification before append; existing unverified intents cannot be upgraded. Root16/16 targeted host methods pass; no valid signed consumption/funding/native/full947 or practical lifetime positive. Source remains outside the unchanged six-identity backend; no external signing authority or direct backend compatibility is inferred. Next connect startup preparation/native signer/submission/confirmation/original-only recovery and qualify lifetime, current state/resources/funding/control and the exact founder artifact/live card. [Evidence and limits](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER; no sensitive live or main operation.

**Current runtime-controller integration (2026-10-26):** offline phases935..946 now derive retained runtime facts, once937PRE raw-Clock IN02 binding and exact phase-specific CPI/v0/token/account metadata. Prefix safeguards remain. Root21 distinct methods pass across20 unchanged initial positives and one corrected test rerun; the first21-method run has one retained test-only decoder error. No valid signed funded/full947/native4.4 or practical original-lifetime qualification. Completion next requires the real signer/submission/confirmation/original-only recovery path and measured whole-prefix lifetime, then current state/Clock/resources/funding/control and founder candidate selection/exact live card. Existing caps/HOLD/authorities remain. [Evidence and limitations](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER; no new live operation or main publication.

**Current M5 loader-prefix controller (2026-10-26).** Imported offline `operate` now binds original phase intents/results and a retained cursor for 0..934, with exact raw account/Clock/fee/bank checks and sequence-bound evidence references. Existing storage caps remain unchanged; orphan/partial evidence stops without adoption. Root16/16 targeted host methods pass (6new+10existing); successful signed funded progression and full post-crypto composition remain unqualified. Next is retained runtime suffix935..946/initializer Clock-seal integration, with whole-prefix cost/native lifetime, fresh state/resources/funding/control and final candidate/live authority still OPEN. [Exact evidence and retained drafts](PIV1_PILOT_STATE.md). No live operation; M4 OPEN_UNWAIVED, M5 NOT READY / NO LIVE TRIGGER.

**Current M5 funding-only controller (2026-10-26).** Imported `operate` now durably binds a candidate manifest and one original funding intent before accepting a matching receipt. It reuses the existing journal with a separate closed domain, source/directory/lock identity, CAS and exact captured-byte/fsync/readback checks. An unverified intent stays UNKNOWN/HOLD; invalid/replacement results refuse without append or credit. Read-only funded PRE0 verification uses retained funding only. No CLI/live dispatcher or 947-phase progression. Root has 17 distinct passing methods across retained/corrected runs: first16 had15PASS/1test failure plus legacy class setup error blocking12; three exact changed/new methods now pass,14 unchanged passes reused. No historical helper repin or whole-legacy lifecycle pass. Valid signed result/funded VERIFY, startup per-phase intent/receipt/Clock/cursor integration, fresh state/funds/resources/native lifetime/control and final candidate/live authorization remain OPEN. [Exact evidence and limits](PIV1_PILOT_STATE.md). No live operation; M4 OPEN_UNWAIVED, M5 NOT READY / NO LIVE TRIGGER.

**Current M5 funding receipt verification (2026-10-26).** The actual candidate `verify_states` path now consumes a closed raw funding receipt and expected digest. It checks the fixed Source-to-H2 transfer, original signed message, declared fee cap/quote, finalized receipt, transaction-bank debit/credit and Clock linkage before deriving one absolute credit. Shared Source balances remain variable after the checked transfer; no extra Source reserve or principal/yield credit is introduced. Root16/16 targeted methods pass offline (5new+11existing). New positives cover unsigned semantics/arithmetic only; zero/invalid signatures are rejected by the unchanged real checker. No successful signed funding admission or funded startup state is qualified. Raw endpoint/genesis and cap remain host declarations, not authenticated transport or founder authority; caller digest is not durable cross-call lineage. Next integrate original funding receipts/provenance into the durable candidate controller; actual funding/control/fresh state/fees and funded positives need later exact authorization/evidence. [Checkpoint](PIV1_PILOT_STATE.md). No RPC/private/actual journal/sign/send/funds/authority/deployment/Mainnet/main publication. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current M5 candidate verification integration (2026-10-26).** The actual operator `verify_states` now consumes a fixed candidate supplied-account verifier: exact60/10 coverage, raw bytes, named large-image limit, Clock and existing Jito security/counter predicates; initializer checks require exact HOST_PREPARATION readback. Caller masks/credit/floor/legacy facts are refused. Root14/14 targeted methods pass offline (11new+3existing); no whole-project pass is claimed. The only complete positive state qualified is historical60-account PRE0. The retained observed H2=151,301,960 cannot fund POST0; later10-account/typed suffix success remains unqualified, and no hypothetical credit is admitted. Fresh source checks cover manifest/helpers, existing Jito pins and operator stability across callbacks. Next concrete blocker: separate verifiable funding admission, then qualify POST0/Write states and complete real retained-receipt/controller integration. Current balances/fees/Clock/lineage/native lifetime/artifact selection/exact live card remain OPEN. [Evidence and limits](PIV1_PILOT_STATE.md). No RPC/private/actual journal/signing/simulation/send/funds/authority/deployment/Mainnet/main publication. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current M5 durable preparation seal (2026-10-26).** The existing operator now has three import-only APIs for one immutable candidate HOST_PREPARATION seal, exact-digest readback and supplied Squads storage verification. The seal commits the exact947-phase preview, regenerated IN02/Clock binding, source domain and separate UNKNOWN5,000-lamport reference in a new exclusive namespace. It accepts no runtimeFacts,936floor or completed parent. Root6/6 new targeted tests pass offline with network denied; prior22 component tests are reused only for unchanged functions, not rerun or claimed as a new whole-suite pass. Old119 operator/24 test AST nodes and four helper sources remain unchanged; no source-pin cascade. This closes durable preparation binding/readback only. Execution lineage, complete prerequisites/funding, actual Clock causality/current state/resources/native lifetime and candidate selection/live approval remain OPEN. Next completion condition: integrate the exact candidate manifest/seal/component checks into the real controller and retained-receipt/full-state admission, without adopting the stopped old parent or treating this preparation seal as execution authority. [Evidence and limits](PIV1_PILOT_STATE.md). No RPC/private/actual operational journal/signing/simulation/send/funds/authority/deployment/Mainnet/main publication. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current M5 runtime component handoff (2026-10-26).** One import-only operator entry now verifies supplied candidate ProgramData/Clock, causal proposal votes, sixteen initialized targets and heartbeat bytes across the ordered935..946 PRE/POST suffix. The initializer Clock commitment is created once at937PRE after the936POST runtime-component floor and remains immutable. This floor does not authenticate recipient funding or complete prerequisites. Root22/22 targeted tests pass with network denied:12 inherited methods (including four explicitly synthetic-image ProgramData methods) plus10 new methods using the real4ccc ELF for the canonical24-stage suffix and bounded refusals. Separate source review reports no remaining demonstrated defect; exact evidence is in the operator register. This is supplied host-component proof, not durable lineage, current chain state or controller admission. Next completion condition: bind this candidate domain to an independently authenticated durable lineage and IN02 seal/readback without adopting the old stopped parent. Whole-state/funding/current Clock/resources/native lifetime, founder candidate selection and exact live approval remain OPEN. No new RPC/private access/signing/simulation/submission/funds/authority/deployment/Mainnet or main publication. M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current M5 candidate preview implementation (2026-10-26).** The existing manifest module now builds and validates all947 candidate preview phases from one compact pinned oracle, derives934Write messages from the exact4ccc ELF, and generates lazy60/10-account PRE/POST descriptors. Observed H2 and its hypothetical4,431,889,280 credit stay distinct; observed-only create refuses insufficiency, Source funding/current fee remain unresolved outside947. Writer8/8 and root8/8 targeted tests pass (existing3+new5); root matches all947 retained reviews and independently checks selected ledgers/storage. Runtime Clock/ProgramData/proposal/heartbeat facts remain explicitly unresolved; no complete state oracle/controller or live readiness. Only the operator manifest digest is maintained; old scopes remain unchanged. Next integrate the durable candidate lineage/IN02seal and strict runtime/controller/readback boundary. [Actual evidence and limits](PIV1_PILOT_STATE.md). No RPC or sensitive operation. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current M5 full public baseline (2026-10-26).** One reviewed official free-RPC observation returns60 coherent accounts (prior47+13 missing security identities), full four ProgramData images matching retained account digests and17 positive contextless rent quotes. Root independently checks literal replies/full bytes and conditional funding. The endpoint still reports finalized457066978/height408558401 with Clock/blocktime12:00UTC at16:48:59 receipt (lag17,339.396s), no sampled progress and same slot as the earlier sample. Freshness/cause remain OPEN; this proves neither cluster-wide outage nor a paid-RPC remedy. H2's conditional gap remains4,431,889,280lamports; no funding. Next build the explicit candidate full manifest/durable seal/controller from these complete public inputs and qualify fresh state/resources/funding/native admission. [Actual scope and evidence](PIV1_PILOT_STATE.md). No source changes or tests/builds rerun; prior source-bound evidence reused. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current M5 initializer compatibility (2026-10-26).** A separately scoped candidate path now binds the current pinned planner, supplied Clock and exact IN02/313-byte initializer, compact1445 bytes/34 ordered roles/nine unsigned packets. The existing Squads parser verifies independently serialized supplied PRE/POST accounts. Writer5/5 and root5/5 targeted tests pass with network denied; root also reproduces the entire retained historical plan from its original public inputs. These are offline/synthetic storage checks, not fresh state, a durable seal or live admission. Old IN01/source guards remain fail-closed; no collector/operator repin or whole legacy-suite success. Next integrate the full candidate manifest/pre/poststate and durable Clock/controller handoff, then current state/resources/funding/native admission. [Evidence and limits](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current M5 candidate helper support (2026-10-26).** Explicit fixed new-candidate identity/947phase APIs and separately scoped exact ProgramData verification are implemented. Root7/7 targeted tests and actual4cccELF expected-byte checks pass; unit synthetic-image and root real-ELF evidence stay distinct. Legacy suites are blocked by3preexisting parent journal/planner `source_pin` setup errors (before0tests; after7new tests+3errors), with no guard bypass. Historical helpers/default/oracle remain unchanged; only two operator helper hashes are maintained. Full new manifest/IN02seal/readback/controller and current Clock/resources/funding/control/native admission remain OPEN. [Exact code, tests, failures and next condition](PIV1_PILOT_STATE.md). No live action or new authority. M4 OPEN_UNWAIVED; M5 NOT READY.

**Current M5 expected-message handoff (2026-10-26).**947startup plus1Source reviewed-message declarations now bind the existing public checker's six expected fields. Network-denied execution/root independent parsing/separate review preserve all962zero signature slots and948actual `zero_signature` refusals; no signature bypass or full operational manifest. Next adapt the historical manifest/state artifact bindings explicitly for the new candidate, preserving old scopes and all state/lifetime/recovery guards. No new RPC/key/signing/funding/deployment action or production/tool change. Prior source-bound tests/evidence reused. [Actual evidence, next source blocker and limits](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED; M5 NOT READY.

**RPC fallback clarification (founder-provided support reply, 2026-10-26).** Continue with the free official RPC while it meets the concrete release requirements; notify the founder of a demonstrated capability/freshness/deadline blocker before they consider a paid plan. The founder relays Quicknode support confirmation that Build supports10 and57 addresses in one Testnet HTTP JSON-RPC `getMultipleAccounts` request, up to100, without a gRPC add-on; normal rate/credit limits remain. This supersedes the earlier reported claim that this HTTP capacity requires a gRPC add-on; historical receipts/failures remain unchanged. The [official method reference](https://www.quicknode.com/docs/solana/getMultipleAccounts) independently documents a general100-address limit, but does not establish this account's Build subscription or endpoint entitlement. Treat Build/Testnet availability as provider-reported and endpoint capability as untested. No subscription, private endpoint access/test, provider switch, spending or deployment is authorized. No paid RPC blocker was demonstrated by the completed47-account sample; the observed Clock/progress reservation remains unresolved and a paid endpoint is not a proven remedy.

**Current M5 full startup preview (2026-10-26).** One source-reviewed free official Testnet run completes4 HTTP/39 reads in25.24s:47 coherent accounts at finalized457066978,17 fresh contextless rents and16 representative exact-message fees. Actual947 startup packets plus one separate Source-to-H2 preview are unsigned;934writes decode/reassemble exact892352B/4ccc ELF,961 startup signature slots are zero, maximum1232B. Startup projected fees4,805,000 lamports use932 explicitly unquoted repeated-write fees; separate Source fee5,000. Conditional Source-to-H2 gap4,431,889,280 is not spending authority. No ALT allocation or new rent system. Clock12:00UTC versus observation15:07:46UTC lags11,266.574004s; contexts remain457066978, cause unresolved. Sampled original validity/margin150 does not prove current chain progress or phase admission. No paid RPC blocker established. Next bind/qualify the exact operational workflow, current state/Clock/resources/funding/control and native signer/durability/replay/recovery admission before the founder card. New artifact unselected; M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER. [Evidence and limits](PIV1_PILOT_STATE.md).

**Current M5 free-RPC preparation (2026-10-26).** One reviewed official Testnet sample produces nine exact zero-signature initializer packets with the existing planner, no missing encoding fields/no ALT setup, and80,000 lamports of actual exact-message fee quotes. Original hash valid with144-height margin only at sample end; all packets remain historical unsigned previews. No paid RPC blocker appears in this step. Next adapt the full new loader/bootstrap/provisioning/heartbeat and source-funding bindings, then exact full budget/resources/fresh signer admission. Preserve canonical H2 rent/Loader-credit and G0 fee/creator-refund roles; earlier G0 Buffer comparison is not a funding instruction. [Actual evidence, conditional H2 shortfall and limits](PIV1_PILOT_STATE.md). No live action or new economics. M4 OPEN_UNWAIVED; M5 NOT READY.

**Current M5 preview (2026-10-26).** One reviewed official Testnet read captures44 accounts at finalized slot456943948 and16 separate contextless rent quotes. Retained-byte governance/ALT/protocol/Clock checks reduce the existing v2 planner from19 to3 missing fields (Squads bufferIndex, original blockhash and last-valid height); plan remains null. The observed Clock/next index are provisional, not live-selected. Next complete/check the transaction-buffer identity and original lifetime, then exact packet/fees/resources/peak funding and fresh admission before the founder live card. No production/tool refactor, private access, signing, funds or deployment. [Actual evidence, funding gap and limits](PIV1_PILOT_STATE.md). Earlier dated entries are historical. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current D-062 — local receiver identities reserved (2026-10-26).** The founder approved the exact two-key generation-only card. One network-denied execution completed two attempts and two new private key files, with durable restricted storage and same-created-FD verification. No existing key was read. Only public identities are bound in `currentCandidateRebinding`; independent public PDA checks pass and the existing v2 planner remains INCOMPLETE with 19 missing state/Clock/ALT/protocol/lifetime fields, no plan/packets or quote. The generation grant is consumed: no retry/replacement, further key access, RPC, signing, funding, authority operation or deployment. Prior dated preparation entries below retain their historical scopes. [Current evidence and remaining condition](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current identity prerequisite (2026-10-26).** A fresh Loader Buffer target is proposed from verified public arithmetic; its chain state/control/funding remain UNOBSERVED. The [exact two-identity generation-only card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md#d-061-future-receiver-identity-reservation--generation-only-approval-card) is prepared for future HTFP/HTFPO, not authorized. Final recipe/source/storage/partial-failure controls receive focused review; only syntax has run, with zero keys. [Actual checkpoint and remaining gate](PIV1_PILOT_STATE.md). No current private/key access, signing, funding or deployment; old Buffer/UNKNOWN retained. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current M5 candidate adaptation (2026-10-26).** The existing package draft now contains one explicit unselected D-061 candidate binding and incomplete v2 initializer input; source hashes, encoded/account sizes and conditional 934-write sizing are checked. Existing pure planners correctly emit no packets/quotes with missing inputs. All historical selected objects/old Buffer/UNKNOWN and executable contracts remain unchanged. [Actual offline checks, reused evidence and next measurable condition](PIV1_PILOT_STATE.md); [single candidate object](PIV1_TESTNET_PACKAGE_DRAFT.json). Future recipient/Buffer identities and current state/rent/funding still block a complete unsigned release package. No new production code, build, RPC or sensitive action. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Current D-061 — address/KIF compatibility LOCALLY VALIDATED; release rebind OPEN (2026-10-26).** Exact address payments and same-signer KIF pass host/CLI, strict SBF and two genuine local System/PDA runtime cases with separate focused review. New local production candidate 892,352B SHA-256 `4ccc59ab4f37d2af98cf2dc3f2b4b1aaf701cb4061cd0315e378c0bae2b69cf2`, IN02/UR02 and unchanged persisted layouts require a newly reviewed affected release package. Historical selected ELF/partial Buffer/UNKNOWN/stopped packages and the separate RPC blocker remain unchanged. [Actual gates, receipt limits and next completion condition](PIV1_PILOT_STATE.md); [founder rule](PIV1_DECISIONS.md#d-061--confirmed--address-based-sol-beneficiaries-signer-owned-kif-and-existing-rent-protection). Future HTFP/HTFPO identities/seeds/current rent/funding and live selection remain OPEN; no public keys generated or private material accessed. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**BP / D-060 main-publication checkpoint (2026-10-25).** Founder-authorized publication includes34 reviewed integration commits through `dcb5679` and one separately reviewed documentation checkpoint. The [operator publication record](PIV1_TESTNET_RELEASE_OPERATOR.json) identifies scope, retained gates and the external final-ref receipt. This is Git publication only: the BO admission/RPC blocker below remains OPEN, optimized timing UNMEASURED, M4 OPEN_UNWAIVED and M5 NOT READY / NO LIVE TRIGGER. No tests/builds/public observations or sensitive operations are repeated for publication.

**Current BO — reviewed helper-lifetime correction; split-slot STOP retained (2026-10-25).** Root31/31 host groups and7/7 fake bridge tests pass. V2's full public guards pass but final lifetime34<40 refuses. New-source v3 then refuses unequal finalized slots456831244/456831243 after4 HTTP/13 RPC; no merged snapshot/replay is accepted, so optimized timing remains UNMEASURED. Next: confirm one complete10-key JSON-RPC access capability before source integration/admission; do not assume Build/gRPC entitlement or buy blindly.57-key suffix remains later only. [Evidence, limitations and next condition](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Historical BN — phase10 private5+5 route implemented; public admission OPEN (2026-10-25).** Explicit seven-source/origin binding covers forward/raw replay/original-only recovery. Root29 distinct host groups pass across retained/corrected runs, plus7 fake bridge tests; failures remain retained. This is synthetic host evidence, not a new public/native lifecycle or live grant. [Exact checkpoint and next condition](PIV1_PILOT_STATE.md). Phase10-only readiness precedes any later57-key suffix qualification. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Historical BM (2026-10-25).** One two5-account observation passes at the same finalized slot456807718 with all10 sampled account predicates. Raw pairs are retained; only an explicit derived view is formed. Production forward/replay/recovery,57-account phases and lifecycle admission remain OPEN. [Actual result and next bounded source-integration condition](PIV1_PILOT_STATE.md). No retry, purchase or live operation; M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Historical BL (2026-10-25).** Quicknode's sampled Testnet identity and one included-history/status check pass; its current access tier rejects the required ten-account snapshot with error `-32615` (limit5). No complete Clock/account guard or readiness follows. [Actual evidence, retained reviews and next access condition](PIV1_PILOT_STATE.md). No retry, paid activation or live operation; M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Historical BI D-059 (2026-10-25).** Inquiry UNSENT; no RPC. [Checkpoint](PIV1_PILOT_STATE.md), [exact draft](PIV1_TESTNET_STARTUP_RELEASE_PLAN.md#testnet-developer-rpc-inquiry). M4 OPEN_UNWAIVED; M5 NOT READY.

**Historical BH D-059 — identity STOP (2026-10-25).** Candidate unselected; oracle unchanged. [Observations and next endpoint condition](PIV1_PILOT_STATE.md). M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Historical BG D-059 — service plan PROVISIONAL (2026-10-25).** No endpoint selected, RPC, activation or test rerun. Verify one documented no-cost candidate before paid procurement. [Current plan, evidence and preserved controls](PIV1_PILOT_STATE.md). UNKNOWN/card remain blocked; M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Historical BF D-059 — no request-shape latency solution demonstrated (2026-10-25).** BF completes three public reads at the same official origin. Both literal unary and ARRAY1 envelopes are compatible; unary history costs3.354865s through raw/HTTP fsync+strict validation versus0.431434s ARRAY1. One ordered pair proves no causal performance difference or future headroom; unary alone exceeds the whole3s aggregate, so no adapter is selected. BE23 passing tests/source are unchanged and reused, without rerun. Full schedule/card remain OPEN. **Next blocker/completion condition:** the fixed official history-RPC latency remains an external release blocker. Prepare one concrete RPC-service/transport feasibility plan supported by primary evidence for archive/finality, the existing commitment/minContextSlot requirements on applicable methods, cluster/genesis/runtime identity, provider trust and operational cost. Preserve all fresh raw/account/Clock/authority/fee,3s aggregate,6s complete-R,>=40 lifetime and original-only recovery rules. Any proposed alternate fixed origin needs separate explicit transport-source/pin/trust review and a new exact live card; no silent provider switch, fallback, immutable-five-source patch or live operation. Stop format probes, unchanged controller reruns and tiny unrelated budget changes. No latency solution or ready live package is selected. [Full actual evidence](PIV1_PILOT_STATE.md). Old UNKNOWN/possible5,000 retained; M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Historical BE D-059 — history admission passes; release latency blocker retained (2026-10-25).** The3s accepted aggregate history budget is reviewed and passes23 host tests. BE retains a complete13.923679s null history response, then stops at predispatch under the new policy. Three guard margins148/138/97 and actual cumulative counters0/.479836777/.954356379s pass; the fourth counter/guard, fourth checker/final-small/sendTransaction draft are unreached. Complete R is retained at5.751181s under6s. This validates fail-closed admission, not network latency or the full schedule. **Next blocker/completion condition:** the accepted-cost protection is CONFIRMED, but variable official history-RPC latency still prevents a supported complete schedule. Assess a bounded public-only compatibility observation of literal unary JSON-RPC objects versus the existing singleton-array form at the same pinned official Testnet origin, without changing provider/cluster/deadlines/queries or normalizing raw bodies. This is an unselected transport-shape candidate, not a demonstrated latency fix; require evidence and separate source review before any adapter or another controller sample. Preserve all fresh history/account/Clock/fee/>=40 predicates and old uncertainty; no generic qualification, budget/threshold weakening or unchanged BA/BB/BC/BD/BE replay. Exact phase10-only activation template/card and final readiness remain blocked; no live request is ready. [Actual checkpoint](PIV1_PILOT_STATE.md). Old UNKNOWN/possible5,000 and all stopped histories remain; M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Historical BD D-059 — initial history issue corrected; final-small margin still refuses (2026-10-25).** The reviewed first history read now precedes new blockhash capture, with a fsynced exact receipt link bound through attempt/replay. The other first-guard reads and all three later full guards stay fresh; 21 host tests pass. BD reaches all four full guard/checker sites (margins148→137→97→53), then stops at final-small39<40. Its postsign history read takes6.852546s; no sendTransaction draft/network block or actual send follows. The six-second response budget passes at measured complete-R fsync5.751053s, using a marker callback, not native proof. **Next blocker/completion condition:** bound the accepted aggregate duration of the three postcapture history reads while retaining every complete raw response before refusal, every fresh guard and the original >=40 margin. A three-second aggregate candidate is PROVISIONAL: compared with BD's7.876831s it targets4.876831s less accepted history cost, an arithmetic target that materially narrows the admitted history-cost envelope, not an empirical saving or future guarantee; whether it covers the one-height deficit and uncertainty must be measured in a distinct sample. Require separate source/review/targeted gates and one distinct supported schedule before the exact phase10-only activation template/card and final independent readiness. Do not tighten an unrelated callback, reduce40, normalize replies, cache history across boundaries, retry/resign/resend or rerun BA/BB/BC/BD unchanged. No live request is ready. [Exact source/package/evidence](PIV1_PILOT_STATE.md). Old UNKNOWN/possible5,000 and stopped test INTENT remain. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.

**Historical BC D-059 — callback correction validated; complete lifetime remains OPEN (2026-10-25).** The phase-10 callback correction is separately reviewed and passes 20 host tests plus three fake-only bridge groups. Complete bounded returned R is fsynced before a new six-second acceptance refusal; late R remains recovery-only, with no retry. Only the bridge check after completed backend return is removed; pre-private guards and immutable backend remain unchanged. The new source-bound package is `af079a3d4b10f1dabec837252ce0680bc1d4cbb829e3ecaebf1bfbeea7304467` (16,144 bytes); Write/Buffer/old lineage are unchanged. BC measures complete-R durability 5.751138s and accepts the six-second budget, but fresh margins147→85→44→27 refuse predispatch versus >=40. The 11.276901s presign singleton history read is a measured latency, not a chain/PIV1 diagnosis. Final-small/fourth checker are unreached; no retry/send. **Next blocker/completion condition:** review a schedule that collects only the first original getTransaction singleton before capturing the new blockhash, binds its exact raw receipt and chronology through SIGN_ATTEMPT/replay, and preserves all other first-guard reads after capture plus all ten fresh reads at each of the three later full guards. This is a PROVISIONAL design candidate, not demonstrated sufficiency. Require >=40 at every original boundary, unchanged Clock/account/authority/fee/intent/UNKNOWN/original-only recovery, then the exact phase-10-only card. Do not repeat or reenter BA/BB/BC unchanged, infer old noninclusion, reduce the threshold or invoke the stopped original controller. No live request is ready. [Full actual evidence and limitations](PIV1_PILOT_STATE.md). Preserve old UNKNOWN/possible5,000, BC injected INTENT and all historical scopes. M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER; no sensitive/main authority.

**Historical BB D-059 — history RPC blocker addressed; lifetime threshold still refuses (2026-10-25).** The new phase-10 controller uses shared [5,1,4] guard batches: all ten requests, arguments/order and strict result/error, account, Clock, fee and lifetime predicates remain unchanged. Capture and retained raw replay both bind three guard HTTP receipts; quote and original-only recovery stay unchanged. The continuation import pin follows the exact new phase-10 source. Root passes 19 host tests (14 phase 10 + 5 continuation), zero failures/errors/skips/socket/process attempts, 190.959647s, including two new singleton/history/receipt-tamper/refusal groups. Original legacy core/manifest/oracle/backend/collector and both native bridges remain unchanged; no on-chain program/dependency/ELF change. The distinct corrected read-only BB trial completes 10/14 allowed HTTP and 32 RPC methods in 30.490682s. Three standalone getTransaction responses explicitly return null; no malformed envelope occurs. Fresh guard margins are 147→134→30; the first two pass and postsign fails `successor_original_new_lifetime_margin`, 10 heights below unchanged 40. Later predispatch/final-small and three remaining checker calls are unreached, so this is not the complete-flow deficit. The callback is a 20.000226s noncryptographic marker stand-in, and one unchanged real checker on the retained public original packet takes 0.370126s; neither proves new native signing/control. Test journal CREATE+SIGN_ATTEMPT and complete returned response are retained; no INTENT or send. No test reentry/retry or new cryptographic signature. Correct the native callback boundary with a tighter accepted-result runtime budget justified by the measured deficit and retained native component evidence, while saving a complete returned response before any new refusal. Review the extra phase-10 bridge check after backend return, which can discard an already completed response; preserve all pre-private checks and the original backend. A six-second accepted-result budget is PROVISIONAL, not an executed native bound or founder decision. Then use a new source/package and separately reviewed fresh read-only schedule; never reenter BA/BB or reduce the >=40 threshold. The exact phase-10-only live card remains incomplete. Original 55 AU records, 13 physical-parent files, old UNKNOWN/actual 55,000/reserved 60,000/possible 5,000, both stopped test histories and old source snapshots remain preserved. Current source changes invalidate old phase-10/continuation test-source bindings; the 19 current host tests replace those affected gates. Unchanged bridge/runtime/build evidence is reused only at its original scope, not upgraded to current native/full-lifecycle proof. No private/profile/key access, native signing, simulation/send, funds/authority/deployment/Mainnet or main publication; actual AU cursor stays 10/949. M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER. [Checkpoint](PIV1_PILOT_STATE.md).

**Current AU / D-058 — STOP/HOLD after nine finalized Writes (2026-10-24).** Buffer create and Writes 1..9 finalized (10/949 phases); last verified payload is only 8,604 bytes, not program deployment. Phase 10 stopped at `post_intent_lifetime_margin`: original margins 147→126→36 miss unchanged >=40 by four, despite valid original blockhash replies. No phase-10 send request followed. One subsequent original-only RECOVER returns UNKNOWN (record 54/tail `8e5cf7b6aa2be23bd6ed08a0fa652a4f58d4141310043b8db5f13e76e8e58a18`), cursor 10, actual fees 55,000/reserved 60,000 lamports. Official status is null at context 456428006; the transaction reply omits both result/error, correctly causing collector `rpc_result_error` and UNKNOWN, not permanent noninclusion proof. Original authorization/12-hour expiry is unchanged; it permits no replacement/fresh hash/retry/renewal/manual terminal override to clear this HOLD. Next is reviewed recovery design preserving original criteria; no further live call or dependent progression. Exact evidence: operator `exactConditionalStartupApproval.nextBoundedUpload`, [pilot checkpoint](PIV1_PILOT_STATE.md). Scoped actual evidence/HOLD review is complete; the public backup is retained and byte-compared. M4 OPEN_UNWAIVED; M5 NOT READY; main unchanged.

**HISTORICAL checkpoints below:** earlier dated “Current”/“Next” labels retain only their original source/scope and do not supersede D-058’s exact conditional grant and current stopped-upload/UNKNOWN HOLD boundary.

**Current assessment — identity CONFIRMED, clone target missed (2026-10-24):** two official read-only replies match exact pinned `4.4.0-beta.1` / features `3993424257`, without full compatibility/readiness proof. Prototype 68/68 passes, but net 0.169664s/replay misses minimum 0.4s/preferred 0.5s; it is REJECTED/NOT ADOPTED. Prototype source/tests are retained; exact original b468/790 and original 57-test evidence apply unchanged. Five-times 0.848319s is arithmetic, not lifetime proof; AK35<40/INTENT remains. Next: source feasibility/review of atomic-stage or scheduling consolidation preserving distinct fresh barriers and original-only recovery; no removable pass or implementation established. Evidence/verified sparse-byte archive: operator `runtimeIdentityAndCloneAssessment`. No new live/private/native/signing authority; M4 OPEN_UNWAIVED/M5 NOT READY / NO LIVE TRIGGER.

**Current lifetime observation — NOT QUALIFIED (2026-10-24):** one fresh current-source late937 compound host flow refuses `post_intent_lifetime_margin`, original headroom 148→61→35 versus ≥40, five short. Raw validity true does not complete later product guards; no observer/SUBMITTED/UNKNOWN/send or retry follows. Synthetic state/Clock/NON-signatures and sparse Write limits remain; real lifetime/fee uses five HTTP calls/13 requests. Unchanged 57/57 evidence is reused, with no new native/private/signatures or live authority. API version 4.4.0-beta.1 is node metadata only; actual runtime identity/compatibility must be checked before a future timing trial, with no automatic migration. Next: a materially sufficient reviewed cost/scheduling reduction with justified target and uncertainty before another fresh ≥40 observation; then actual state/Clock/runtime/resources/funding/final card. Exact reviewed refusal/verified sparse-byte backup: operator `currentCompoundLifetimeObservation`. M4 OPEN_UNWAIVED/M5 NOT READY / NO LIVE TRIGGER; D-056/D-057 consumed.

**Current source-work correction — scoped minimum met; lifetime/readiness OPEN (2026-10-24):** replay-local SHA sharing retains every fresh source read/check and all dynamic guards; the validated phase index preserves original fallbacks. Root's first run passes 57/57 focused host tests. One fresh sparse synthetic 937-prefix pair returns identical complete states at 4.965143s enabled first versus 6.274904s literal SHA second, net 1.309761s: minimum 1.2s met/preferred 1.6s unmet. Indexing is enabled in both; five-times 6.548806s is arithmetic, with no whole-change or compound lifetime proof. No old fixture is rebound; historical 148→41→15/25-short refusal stays preserved. **Next completion condition:** one reviewed fresh current-source original-lifetime compound observation retaining ≥40 at all unchanged boundaries, then actual state/Clock/resources/funding and final independent readiness/card. Evidence, verified actual sparse-byte archive and synthetic/sparse limits: operator `replaySourceWorkCorrection`; archive comparison does not validate unmaterialized declared Write hashes. No new RPC/signatures/private/native/live/main authority; M4 OPEN_UNWAIVED/M5 NOT READY / NO LIVE TRIGGER.

**Current compound lifetime observation — schedule NOT QUALIFIED (2026-10-24):** one fresh current-source late937 BOOTSTRAP host flow stops at `post_intent_lifetime_margin`: original headroom 148→41→15, a 25-height deficit against ≥40. Raw original-validity remains true, but the remaining post-INTENT guard set is not completed. Quote-to-postreply 30.306160s; compound action 38.223428s. A/B/INTENT are durable; no interception/SUBMITTED/UNKNOWN/forwarding. Five official read-only HTTP calls/13 requests cover lifetime/fee; accounts/rents/Clock/history and fake NON-signature delays retain host seams. No retry, actual signing or public account-readiness proof. Exact evidence: operator `compoundLifetimeObservation`. Reduce late-controller cost sufficiently on this VPS before actual state/Clock/resources/funding and final readiness; no lowered threshold or unchanged repeat. AH's reviewed 49/49 host gate remains retained and unchanged; it is not a late937 lifetime pass. D-056 remains consumed, D-057/main `2c10794` unchanged; integration only, M4 OPEN_UNWAIVED/M5 NOT READY / NO LIVE TRIGGER.

**Retained runtime assessment — candidate REJECTED, release blocker OPEN (2026-10-24):** PyPy is slower in the fixed four-replay comparison and postflight finds 13 extra cache paths associated with startup; pre-hook timing is inferred, not traced. Matching states and zero post-hook counters do not qualify the runtime or original lifetime. Exact results/failure limits: operator `runtimeFeasibilityAssessment`. Only this VPS is available; no materially sufficient solution is selected. Original-hash ≥40-height dispatch and remaining state/Clock/resources/funding/final review stay OPEN; D-056 consumed, M4 OPEN_UNWAIVED/M5 NOT READY / NO LIVE TRIGGER.

**Current lifetime preparation (2026-10-24):** redundant replay descriptor rendering is removed without a state/result cache or skipped source/account/Clock/raw/authority/fee/recovery check. Root validates 33 unique focused methods across the initial 33 and corrected 2-method runs (35 executions, initial 3 assertion failures retained); the corrected fixtures explicitly verify the existing independent raw PRE load and exit-time source tamper refusal. The exact historical Q profile supports targeting this duplicate work, not current speed or original-lifetime sufficiency. No large fixture is rebuilt/rebound and no native/key/RPC/live operation runs. D-056 remains consumed; backend/ELF/runtime evidence retains its original scope. Next: supported current original-height/lifetime schedule, coherent state/Clock/resources/funding and one final readiness/card. See current pilot/operator `lifetimeRenderingCorrection`. **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

**Current real native control CONFIRMED for exact reference only (2026-10-24).** D-056's fresh one-attempt scope completes: actual approved profile/six-key reads, six signatures on the fixed zero-blockhash message and separate cryptographic verification; native 1.5890168603509665s/checker 0.13350068219006062s. Two official public reads precede private work. No content/path disclosure, key generation, simulation/send/funds/authority/deployment; zero spending. Exact public receipts/backup: operator `freshNativeControlQualification` and pilot checkpoint. Scope consumed/STOP; old D-055 remains stopped, result cannot be adopted into a live journal. Component control/timing is not controller/lifetime, independent custody or Testnet execution. Next close current-source original-height scheduling/late costs, phase-time state/Clock/resources/funding and final independent readiness. Prior50/50/source/artifact evidence reused, not rerun. M4 OPEN_UNWAIVED/M5 NOT_READY.

**Current local metadata gates pass; native-only grant pending (2026-10-24).** The exact authorized ancestor4 single-bit repair and same-sequence complete recheck pass: 6/6 complete key paths/leaves, original profile leaf absent. No contents/profile/RPC/signing/deployment. This closes observed metadata blockers only, not control or future availability. A fresh exact native-only proposal binds new reference `be4c8ef7…`, unchanged sources/zero-blockhash packet/profile and completed metadata evidence; it needs separate explicit authority and does not renew D-055. Exact package/pins/limits: current card/pilot/operator `sharedDirectoryRepairAndNativeProposal`. No unchanged suite/build rerun; prior 50/50 evidence reused. Native/lifetime/final readiness OPEN; M4 OPEN_UNWAIVED/M5 NOT_READY.

**Current private-input metadata result (2026-10-24):** all six existing key-file leaves meet metadata predicates, fixed profile output is absent, and all other observed directories pass; exactly one shared ancestor4 (dev64770/ino3650348, uid/gid1001, `0775`) still fails group-write policy. Thus 6/6 leaf checks pass but 0/6 complete paths pass. No contents/mutation/profile/RPC/signing or control proof. Next proposed correction and complete metadata recheck are one bounded sequence in the card; not executed here, no sensitive renewal. Evidence/backup: current pilot/operator `completePrivateInputMetadataInventory`. Prior 50/50/source evidence reused. Native/lifetime/final readiness OPEN; M4 OPEN_UNWAIVED/M5 NOT_READY.

**Current local guard correction completed (2026-10-24):** explicit founder authorization covers the exact single ancestor3 group-write removal only. One same-fd `fchmod`/fsync/postcheck confirms `0775`→`0755`, unchanged identity/uid/gid, no other bits. This closes that observed directory-mode blocker; descendants/leaf, native control/cost, lifetime and final readiness remain OPEN. No keys/profile/RPC/signing/deployment or stopped-scope renewal. Evidence/independent public review/backup: operator `nativeProfilePermissionRepair` and current pilot checkpoint. Next proposal is remaining exact-chain metadata only, not renewed signing. Prior 50/50/source/artifact evidence is reused; M4 OPEN_UNWAIVED/M5 NOT_READY.

**Current demonstrated local blocker (2026-10-24):** the separately scoped metadata-only diagnosis observes mapped ancestor 3, uid/gid1001, mode `0775`; group-write fails the unchanged guard. It stops before descendants/leaf, with no content read, permission change, profile, RPC or signing. The old STOP remains historical/unlocalized at its own time. Proposed exact repair is one directory `0775`→`0755`, subject to the [card's fresh checks](PIV1_TESTNET_STARTUP_AUTHORIZATION.md#local-profile-metadata--current-refusal-and-proposed-repair-2026-10-24); no repair or renewed native run is authorized by the diagnosis. Deeper guards and all native/lifetime/final readiness criteria stay OPEN; M4 OPEN_UNWAIVED/M5 NOT_READY. Exact public evidence/review/backup: operator `nativeProfileMetadataDiagnosis` and current pilot checkpoint. Prior 50/50/source/artifact evidence is reused, not rerun.

**Current actual native-only outcome — STOP_BEFORE_NATIVE_NO_RETRY (2026-10-24).** D-055 records “on avance” as approval of the exact one-run qualification at `687e947`/reference `08b36129…`, not startup authority. Root ran the reviewed recipe once: two official read-only HTTP 200 replies confirm genesis and zero-blockhash invalidity at finalized context `456111054`; then `PRIVATE_PROFILE_PREPARATION` refused. The executed flag reports no profile creation; no native-attempt/backend/key-content read/signature/timing, fees/rents/funding, simulation/send/authority/deployment/Mainnet followed. Approved directory metadata may have been read; the refusing protected-directory/exclusive-creation precondition remains unlocalized, not a proven permissions failure or a global zero-metadata result.

Public-only profile reconstruction and lexical checks pass (1,142 bytes/`e35d860b…`). Actual public-receipt review confirms STOP only; exact receipts and verified public backup are in `nativeQualificationExecution`, the card and pilot checkpoint. Preserve the stopped run/candidates unchanged; no automatic retry, repair or scope renewal. Next proposed bounded work is metadata-only diagnosis of the exact mapped parent chain/fixed profile leaf under its own recorded scope, with no key contents/discovery/mode changes/profile creation/RPC/signing; it is not performed or authorized by the failed run. Prior 50/50/source/artifact evidence is reused. Actual control/cost, original-height/lifetime, phase-time resources/funding/Clock and final readiness remain OPEN. **M4 OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.**


**Current native-only authorization package — PENDING_AUTHORIZATION (2026-10-24).** The [separate qualification card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md#separate-native-only-qualification--pending_authorization-2026-10-24) freezes one existing six-signer zero-blockhash bootstrap reference, qualification-only manifest hash `08b3612953962bdaec87b041b432dd5ab84111de2be05574c8901006bd1b8eb6`, null production lineage/lifetime/fee, exact source/profile policy, two future public genesis/invalidity reads, 300-second post-approval receipt rule and one bounded native invocation followed by direct packet verification/STOP. No code/schema/mode or production state changes. The existing broad v2 parser label conveys no startup/SEND authority; no live operator import/adoption is allowed.

Only pinned tracked public setup declarations were parsed and the exact profile hashed in memory; zero referenced private-file metadata/content reads, profile creation, key/signature/RPC/native worker/test/build execution. Existing 50/50/source/artifact/runtime evidence is reused at its original scope. This closes the separately reviewed authorization-ordering proposal (PASS proposal only); explicit exact founder approval remains pending and it does not close actual native control, original-height/lifetime/native cost, coherent phase-time resources/funding or final readiness. **M4 OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** Exact review/byte-audit receipts and verified public backup are in operator register `nativeQualificationProposal` and the card; old records remain historical.


**Current supported freshness correction (2026-10-24):** five typed Jito rules now validate mutable counters under the selected security/identity profile and bind complete raw digests in SEND/INTENT/POST replay. Root50/50 focused groups and the unmocked two-retained-observation probe pass; source/actual review remains scoped to these bytes. Original oracle, complete coverage and security/cap/recovery controls stay intact. No production PRE, native signer/control or real lifetime headroom is proved; replay cost changes also affect later Writes through historical non-Write records. Next native-control authorization boundary, actual original-height/native costs, coherent phase-time state/resources/funding and final readiness/card. M4 OPEN_UNWAIVED/M5 NOT_READY/NO_LIVE_TRIGGER; D-049 separate exact live authorization remains mandatory. See the current pilot checkpoint/operator register `jitoFreshnessCorrection`.

**Current readiness review — instruction loading corrected; release blockers unchanged (2026-10-23).**
Actual 32-KiB instruction truncation was confirmed and root `AGENTS.md` simplified with canonical constraint/history references. This is an instruction-loading correction, not product/runtime or deployment validation. The independent complexity assessment preserves required release controls and identifies repeated instructions/status/unchanged verification as avoidable growth. Official Solana CLI 4.2.0 version/help supports evaluation of ordinary Buffer-upload reuse only; expiry re-sign/resend and exact-message/governance equivalence remain unproved, so no replacement is selected.
The current pilot checkpoint records the shortest path and exact evidence receipts: disk plus enforced whole-run serialization/recovery capacity; legitimate Clock/seal, current original-height lifecycle and remaining controller proof; exact resources/funding and real signer-control authorization boundary; one final independent review and existing approval card. About 4.34 GB free remains insufficient. Native control is unexecuted, not a passed conditional precheck. No new signing/private reads or other live operation is authorized. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 and all existing criteria remain intact; this review does not waive a blocker.

**Retained capacity checkpoint — whole-upload evidence and host storage blockers (2026-10-23 Europe/Warsaw).**
Root independently reproduces the selected949-phase account-base64 payload subtotal: **4,827,430,700 bytes**, comprising4,466,412,288 for936Writes and361,018,412 for the other13phases. SEND retains one prestate copy; recovery retains three proof-subset copies and, for full57-account phases, two additional complete-snapshot copies. This is only a lower bound: governance gates, JSON/HTTP metadata, requests, journal, retries and filesystem allocation are excluded. The earlier Buffer-only subtotal remains historical and is not a whole-run bound.
Independent review also identifies a concrete accepted-input counterexample: one valid16-MiB whitespace-padded SEND response per phase alone totals **15,921,577,984 bytes**, above the existing8-GiB aggregate ceiling. Current admission guards stop safely; they do not guarantee completion. No response padding, RPC, native collection, new test/build or full-run fixture is executed. All executable/test/dependency/artifact bytes and prior passing/failed evidence remain unchanged and retain their original scopes.
At the retained root observation, only **4,349,784,064 bytes** are free. Even payload plus the2-GiB reserve requires6,974,914,348 bytes; the shortfall is2,625,130,284 before omitted costs. Reserving the existing8-GiB evidence ceiling,128-MiB journal and2-GiB floor gives a **10,871,635,968-byte planning threshold**, still excluding physical allocation and unrelated growth. Restore at least11GB free, with further headroom; this is a disk planning target, not proof of capacity/readiness. No historical evidence/cache/file is removed or rebound.
**Next completion condition:** restore host headroom and enforce source-derived successful-action serialization envelopes plus a finite failure/recovery reserve within unchanged limits. The proposed1-MiB per-success allowance is DESIGN ONLY / UNIMPLEMENTED / UNPROVED. Retain every failed raw attempt and preserve original-signature recovery: post-INTENT failures must not make the committed preflight prefix unreplayable. Then close legitimate Clock/seal, original-lifetime/native-control and twelve remaining-packet/resource/funding checks and final independent readiness. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 separate exact completed-package live authorization remains mandatory. No keys/private reads, new signatures, Solana RPC/simulation/send, funds, authority, deployment or Mainnet operation. Integration only; main b7e30b2/protected3677fee unchanged. See the capacity continuation in the existing operator evidence register.

**Retained technical checkpoint — governance readbacks before captured packet lifetime (2026-10-23 Europe/Warsaw).**
For captured PREPARE at current initializer4/8, the existing PRE/POST_VOTE collection and durable gate insertion now precede blockhash capture/signing. The quote must name that exact gate predecessor; each recapture recollects, future gate boundaries refuse, and changed/missing/corrupt gates cannot use the legacy fallback. Genuinely unquoted preparation retains the existing SEND collection. No action/record schema, source pin, margin, authority, fee or economic rule changes.
Fresh replay securely rereads all15 gate artifacts and the exact bound terminal parent SEAL, derives the actual context minimum, and consumes unchanged pure storage/Clock checks with source-derived PDA facts. SEND retains its fresh57-account/authority/rent/fee/auth/original-lifetime/post-INTENT checks; SEND and replayed INTENT reject Clock regression against the gate and enforce current checked-i64 POST timelock arithmetic. No collection, Node helper or validation-result cache is added to the new pure readback validator.
Root validates **26 unique focused groups** across retained and corrected runs, including 4 new and22 relevant regressions, with separate source/actual review. The initial26 run has25 passes/one incomplete controller-fixture error; after adding four public prior-state fields, both affected controller groups pass. Product code is unchanged between runs; original executed bytes/error remain. Selected public unsigned packets, pure raw validation and actual exclusive quote capture/verification run. Parent semantic/BIND_SEAL validation is an explicit prior-state seam; scheduling uses an in-memory journal/replay, authorization and public-I/O seams. No actual SIGN, complete send flow, native collector/signer, new signatures or network runs. Source relocation removes the collection and three full replay call sites from these two postquote intervals; new pure validation still costs local work. No executed8-pass count, wall-time improvement or lifetime headroom is claimed. Unchanged broader suites/build/runtime and all older measurements retain their scopes; no large history is rebuilt or rebound.
**Next completion condition:** demonstrate the remaining original-lifetime schedule with real height progression, native key control, legitimate actual Clock/seal and twelve unreconciled packets (bootstrap plus eleven successors), exact phase resources/funding/evidence/retry capacity and final independent readiness. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 separate exact completed-package live authorization remains mandatory. No private/key reads, new signatures, simulation/Solana RPC/send, funds, authority, deployment or Mainnet action. October21 observations/D-051 stay historical; integration only, main b7e30b2/protected3677fee unchanged; preserve2GiB.

**Retained technical checkpoint — complete native signer/checker acceptance windows (2026-10-23 Europe/Warsaw).**
The operator's native signer and signed-packet checker each enforce a **20-second monotonic result-acceptance window starting at function entry**. Signer pin/payload work and spawn are included; consumed startup budget refuses before invocation. A complete parsed response is accepted only after cleanup and a fresh deadline check. The checker likewise includes trace/payload construction and the unchanged pinned helper through return. Late signer output leaves the original durable SIGNER_ATTEMPT unresolved; no IMPORT or automatic resign follows. Existing source/authorization/signature/state/fee/lifetime/UNKNOWN guards remain. Backend, checker/journal helper, previous RPC30/collector180 paths, all other operator definitions and prior globals are unchanged. This bounds accepted results, not OS execution/cleanup duration, actual key control or whole-transaction headroom.
Root passes **25/25 focused groups first execution**, including 3 new boundary groups and 22 operator/backend/full-account regressions. Tests use fake child/clock/parser/checker-return seams and public historical signatures; no actual signer, key/private read, signing, network or collector child runs. Separate source/actual reviews pass. Unchanged broader suites, builds/runtime, selected artifact and earlier timing evidence are reused at their original scopes. The old post-spawn timeout fixture is adapted for the new entry check without weakening its assertion.
**Next completion condition:** establish supported original-lifetime scheduling with real height progression and actual or bounded remaining costs, legitimate parent/Clock/seal and twelve unreconciled packets (bootstrap recovery plus eleven successors), exact phase resources/funding/evidence/retry capacity and final independent readiness. Component acceptance caps cannot be added into a guaranteed whole-action bound; native key control remains open. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 separate exact completed-package live authorization remains mandatory. No new private/key reads, signatures, simulation/Solana RPC/send, funds, authority, deployment or Mainnet action. October21 observations/D-051 stay historical; integration only, main b7e30b2/protected3677fee unchanged; preserve2GiB.

**Retained technical checkpoint — bounded native governance and original-signature collection (2026-10-23 Europe/Warsaw).**
Native governance/recovery collection now runs the unchanged pinned collectors in one fixed isolated worker, preserving `_transport=None` and FIXED_ORIGIN_TLS. A **180-second monotonic result-acceptance cap** covers the worker and parent receipt checks; this is neither a whole-operator/lifetime guarantee nor an OS hard-real-time cleanup bound. The parent securely rereads the exact canonical manifest and every listed artifact, request, original signature or parent/stage/seal binding. It retains the leader's waitable identity until group cleanup and reaps it before returning; an unexpected group-signal failure refuses acceptance even if direct-child cleanup succeeds. Descendant termination after a failed signal is not claimed. Late/incomplete output is not adopted; partial exclusive directories remain evidence only. An interrupted recovery leaves the durable original INTENT and fee reservation unresolved, without cursor advancement, resend or replacement. Existing authoritative journal replay remains mandatory. Proxy/TLS override refusals and all prior resource/evidence/security limits stay intact.
Root passes **28/28 focused groups**, including 7 new groups and 21 relevant operator/RPC/full-account regressions, under connection/DNS and forbidden-child denial. Separate source and actual reviews pass. Worker/process/clock/waitid/HTTP boundaries are explicit host fakes; no actual collector worker, TLS, native signer or chain request runs. Unchanged lifetime/backend/receipt/rules/application/build/runtime evidence is reused. Earlier timing retains its exact older source/history; no complete-startup headroom follows.
**Next completion condition:** establish original-lifetime sufficiency with actual or explicitly bounded native signer/checker/public-I/O costs and real height progression, legitimate parent/Clock/seal and twelve remaining packets; close exact phase resources/funding/evidence/retry capacity and final independent readiness. Native key control remains open. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 separate exact live authorization remains mandatory. No private/key reads, new signatures, simulation/Solana RPC/send, funds, authority, deployment or Mainnet action. October21 observations/D-051 stay historical; integration only, main b7e30b2/protected3677fee unchanged; preserve2GiB.

**Retained technical checkpoint — production RPC response deadline and durable uncertainty (2026-10-23 Europe/Warsaw).**
The production Rpc transport for PREPARE/SEND now enforces one **30-second monotonic response-acceptance deadline**, including its isolated fixed child. The child calls the unchanged pinned fixed-origin TLS collector. Input/output/body/header bounds and complete canonical framing are checked; partial stdout is never HTTP evidence. Only a complete validated error frame from a successful child exit may retain genuine partial HTTP bytes. Failure kills the process group, falls back to the direct child when signaling fails, and unconditionally waits before reporting failure. This is an acceptance deadline with cleanup before failure, not an OS hard-real-time termination guarantee. Already emitted bytes may still be processed remotely: a timed-out send keeps its original durable INTENT/UNKNOWN, fee reservation and original-signature-only recovery; no retry, resend or replacement is enabled. Quote/preflight failures send nothing.
Production Rpc requires system-default TLS and rejects all existing proxy variables plus nonempty SSL_CERT_FILE/SSL_CERT_DIR/SSLKEYLOGFILE/OPENSSL_CONF/OPENSSL_MODULES/OPENSSL_ENGINES before spawning. The child receives only the pinned repository environment. Injected transports retain their explicit test mode; native c.collect/r.collect still receive no injected wrapper, preserving FIXED_ORIGIN_TLS provenance. Their own whole-operation deadlines remain **OPEN**. Only bounded_transport changes among 55 prior definitions; replay, operate, Journal, main, signer, accounting, state and lifetime/fee/resource predicates stay unchanged. Prior globals and older collector/readback/checker/journal/backend/oracle files remain unchanged.
Root passes **30/30 focused groups first execution** (eight new and 22 relevant regressions), suite118.078 s/runner118.648 s/process118.824 s. The exact worker literal runs only in-process with fake HTTP/streams/resource calls; process/clock/selector/pipe tests are fakes. Historical signatures and existing full-host synthetic seams remain. Python network/forbidden-child attempts are zero;136 pinned public Node helpers run. No actual Python transport child/TLS/native signer/key control is proved. Separate source/actual reviews pass; the cleanup error was corrected before execution and the unexecuted draft and executed final bytes are retained. Unchanged backend/handoff/receipt/rules/CLI/Node/application/runtime evidence is reused, not rerun. No new large fixture is built; all45,039 prior performance-fixture files precede this turn's metadata baseline and its7,503-record tail is unchanged. Its44.445-second result retains its older exact source/history, never rebound to this change. Its synthetic b*64 parent/absent base cannot satisfy actual BIND_SEAL and is not a complete-governance proof.
**Next blocker/completion condition:** bound native governance/recovery collector execution without changing origin/mode/evidence/journal semantics, then establish original-lifetime sufficiency with actual or explicitly bounded signer/checker/public-I/O costs and real height progression, native key control, a legitimate parent/Clock/seal and twelve remaining packets, exact phase resources/funding/evidence/retry capacity and final independent readiness. No margin reduction or automatic HOLD repair. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 separate exact completed-package live authorization remains mandatory. No private/key reads/new signatures, simulation/Solana RPC/send, funds, authority, deployment or Mainnet operation. October21 observations/D-051 stay historical. Integration only; main b7e30b2/protected3677fee unchanged; preserve2GiB.

**Retained technical checkpoint — exact current-source late-bootstrap controller measured offline (2026-10-23 Europe/Warsaw).**
A fresh source-bound history completes Buffer creation plus 936 Writes (7,497 records). The canonical next bootstrap consumes all six ordered signer slots, 57 prestate accounts and 14 rents through the unchanged current controller. PREPARE/SIGN use durable-only receipts; SEND retains its report. Actual postquote/pre-dispatch replay counts are **eight (1+4+3)**. One measured flow takes **66.241 s**: PREPARE15.797/SIGN22.050/SEND28.394; original quote to fake dispatch is **44.445 s**. Whole process74.004 s includes the separately denied live promotion6.316 s and initialization. Prior118.213 s/eleven-pass evidence keeps its older source/history; these are single observations of the same canonical workload, not identical-byte, OS-cold or statistical benchmarks.
**Seams and limits:** both the signer and crypto/trace gate are explicit fakes; public transport/Clock/heights/finality and bulk construction are synthetic. Actual message/role/source/raw/account/authority/fee/rent/authorization/lifetime and durable controls execute. One process shares caches across the three actions. Native signer/checker costs, actual height progression, real lifetime headroom and full949 readiness remain unproved. Bootstrap is only fake-SUBMITTED, not recovered; twelve packets remain. No wall-time-to-height inference or margin reduction is made.
Root verifies/fsyncs all **45,039 fixture files**, rechecks the complete 7,503-record chain, and preserves the old fixture metadata/tail. Source/actual reviews pass. Python network/native/forbidden-child attempts are zero; one pinned public Node decoder runs. Product/program/dependencies/artifact remain unchanged; the reviewed **41/41 groups and prior CLI/Node/runtime evidence are reused**, not rerun. Capacity is recovered through two exact verified reversible public Cargo-cache archives (1,604 files, two real restoration demonstrations); pinned files, excluded paths and executable hashes stay intact. Actual prebuild9,117,286,400 bytes passes the unchanged8,589,934,592 guard; post-audit4,387,622,912 bytes exceeds the2-GiB floor. The first read-only inventory STOP on root-owned/hardlinked candidates is retained; those candidates are excluded, never changed. Archive manifests/journals and durable public-source backups provide the recovery path.
**Next blocker/completion condition:** establish a supported original-lifetime schedule including actual or explicitly bounded native signer/checker and public-I/O costs, then recover bootstrap and reconcile the twelve remaining canonical packets with exact phase resources/funding/evidence/retry capacity and final independent readiness. This observation closes the missing current-controller timing evidence only. Native key control and lost-response/expired-authorization HOLD remain open. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 exact final live authorization remains mandatory. No keys/private reads/new signatures, simulation/Solana RPC/send, funds, authority, deployment or Mainnet operation. October21 observations/D-051 stay historical; integration only, main b7e30b2/protected3677fee unchanged.

**Retained technical checkpoint — private rules-code lifetime within each replay (2026-10-23 Europe/Warsaw).**
Replay lazily creates one private rules module/API, shares only that code and its trusted globals inside the invocation, and independently invokes the captured real loader before successful return. Both loads hash the rules file and verify all eleven primary source pins using fresh globals. Every per-record Clock/window/raw/account/state predicate still executes; each active-phase manifest source pin remains. No module, state, account, authorization or validation result is cached across replay/fsync/callback boundaries. Paths with no rules remain lazy; failures return no accepted state. Persistent source changes refuse entry/use or return, including spoofed reused provenance dictionaries. This is sampled provenance, not an atomic guarantee against privileged transient changes restored between checks.
Root passes **41/41 focused Python groups first execution**, including five new groups and the prior receipt/controller regressions. Tests cover two independent loads, fresh globals after success/failure, real temporary copied rule/primary tampering, unchanged Clock/coverage/raw refusals, laziness and fsync/public-callback isolation. Separate source/actual reviews pass; Python network/native-backend guard attempts remain zero. The prior three CLI cases, eight handoff/four Node groups, direct-loader/cache/lazy tests, 949-message audit and builds/runtime are reused; main/operate/Journal.append and the receipt contract are unchanged.
One paired **ALGORITHM-ONLY** experiment applies the candidate replay function to the exact old copied namespace over the unchanged 7,503-record history. Old source/auth/quote bytes and checks stay old; only the reviewed replay AST is substituted. Complete 23,617,726-byte canonical states match SHA256 `0c6ae1858cf3f079503fad593a404053f45f1429ecff175d93ca033c2c2088f9`; inputs/tail/journal metadata remain identical. Fresh loader calls fall **4,688→2**, with observed isolated replay **11.159→6.184 s** (process13.548/8.485 s). The pair uses separate fresh processes/empty image+Buffer caches, guards and one observation each; it is not OS-cold/statistical or a new source-bound operator/action/full-flow/lifetime/native-control proof. No old history is adopted or rebound; no large fixture is copied or rebuilt.
The explicit PREPARE/SIGN receipt mode still removes two reporting passes; its supported small-host regression again checks eight versus ten postquote/pre-dispatch passes using historical signatures and declared full-host/public-I/O seams. **Next blocker/completion condition:** demonstrate the exact current-source canonical eight-pass preparation/sign/send schedule under original lifetime/margins and actual or explicitly bounded signer/checker costs, then close twelve remaining packets, phase-time resources/funding/evidence capacity/retries, native control and final independent readiness. Do not extrapolate eight times the isolated algorithm timing into headroom. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 exact final live authorization remains mandatory. No private keys/new signatures, simulation/Solana RPC/send, funds, authority, deployment or Mainnet operation; October 21 observations and D-051 remain historical. Integration only; main b7e30b2/protected3677fee unchanged; preserve 2 GiB.

**Retained technical checkpoint — explicit durable-only PREPARE/SIGN receipts (2026-10-23 Europe/Warsaw).**
The opt-in CLI `--output-mode COMMIT_RECEIPT` supports PREPARE/SIGN only; REPORT remains default. Receipt mode skips only the final informational reporting replay and acknowledges the exact fsynced final record after stable-lock/secure-byte readback. Its dedicated schema includes `postCommitReplayPerformed:false`; it carries no derived state, readiness, authority or signer-control claim and cannot replace any existing strict request/authorization/response. Post-write source/raw changes can coexist with this durable-only receipt; the next action independently replays and refuses before new signing/send effects. Default REPORT still rejects those changes in its final replay. All entry, precommit, pre-signer post-fsync, callback/IMPORT, SEND/intent/auth/lifetime/HOLD checks remain. No validation-result cache, extra journal record or fee scope is added.
Root passes **36/36 focused Python groups first execution**, including five new groups. The same supported small-host captured PREPARE→injected SIGN→SEND path actually consumes ten postquote/pre-dispatch full replays with REPORT and eight with receipts (1+4+3). It uses historical real signatures with existing explicit synthetic full-host ELF/account/message and public-I/O seams, not the canonical six-signer late bootstrap. Tests retain one-send/UNKNOWN, post-fsync next-action refusal, unchanged default reports, uncertain commit/record-change refusal and callback-tamper original-attempt HOLD. Three CLI operations and separate source/actual reviews pass; Python network/native-backend counters remain zero. Unchanged eight handoff/four Node groups, pure cache/lazy tests, 949-message audit, builds/runtime and October 21 observations are reused.
A read-only profile opens the unchanged 7,503-record prior-source fixture through five exact copied retained sources; current replay AST matches. The known tail and journal namespace/size/mtime/ctime remain unchanged. **4,688 rule-module/provenance loads dominate attribution** (6.691 s cumulative including overlapping 5.055 s source verification in a 15.924 s profiled replay). Profiling overhead is included; this is neither a new product-flow latency baseline nor proof of lifetime headroom. No old receipt/source binding is rewritten and no large fixture is rebuilt/copied.
**Next blocker/completion condition:** implement and separately prove a replay-local rules-code lifetime with independent fresh loader/all-source checks at entry and successful return, unchanged per-record Clock/raw/account rules and no reuse across replay/fsync/callback; then measure the remaining eight-pass complete schedule and close twelve remaining packets, exact resources/funding/evidence capacity and native-control/final-readiness gaps. That optimization is DESIGN ONLY here. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 exact final live authorization remains mandatory. No real keys/private reads/new signatures, simulation/Solana RPC/send, funds, authority, deployment or Mainnet operation. D-051 and old observations remain historical. Integration only; main b7e30b2/protected3677fee unchanged; preserve 2 GiB.

**Retained technical checkpoint — post-signer replay merged into mandatory fresh import validation (2026-10-23 Europe/Warsaw).**
SIGN no longer performs a standalone post-callback whole-prefix replay. Its mandatory IMPORT precommit replay still freshly rederives all source/raw/request dependencies and compares the complete retained signer attempt to the original local attempt before writing. Current-request consumption and unique attempt insertion preserve the old equality check. Stable lock, callback-adjacent authorization/backend checks, public signature verification, pre-signer post-fsync replay, final report replay and all SEND/intent/lifetime/HOLD controls remain. Invalid historical raw can now incur bounded public signature-check work before refusal; it cannot commit IMPORT or invoke keys/transport through that checker. No validation cache, reused pre-fsync result or margin reduction is introduced.
Root passes **39/39 targeted Python groups in one execution**, including three new methods. Instrumentation consumes five full SIGN replays instead of six. Tests reject a replay-valid but changed attempt mode and historical quote bytes changed inside the fake callback before IMPORT; the durable original SIGN_ATTEMPT remains unresolved and blocks retry/prepare/send. Separate source/actual reviews and nullable CLI pass; Python connection/DNS and native-backend guards record zero attempts. Historical public signatures and existing explicit synthetic full-host ELF/account/message/transport seams remain. Unchanged four Node groups, rule-cache/lazy-loading tests, 949-message audit, builds and runtime evidence are reused.
**Scope of progress:** the unchanged surrounding path now structurally requires ten instead of eleven postquote/pre-dispatch full replays. This is not a new late-upload wall-time result: the prior 118.213-second/eleven-pass measurement and physical fixture retain their exact older source scope, untouched. No new 937-prefix fixture, native signature/control cost, real Clock/height progression or practical lifetime headroom is claimed.
**Next blocker/completion condition:** further reduce or schedule the ten remaining passes with equivalent fresh source/raw/account/authority/auth/lifetime validation across durability/callback boundaries, then demonstrate the supported complete schedule, twelve remaining packets and exact resource/funding/evidence sufficiency. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 exact final live authorization remains mandatory. No real keys/private reads/signing, simulation/RPC/send, funds, authority, deployment or Mainnet operation. October 21 public observations and D-051 remain historical. Integration only; main b7e30b2/protected3677fee unchanged; preserve 2 GiB.

**Retained technical checkpoint — unused replay work reduced; controller lifetime gap measured (2026-10-23 Europe/Warsaw).**
Two small changes remove unused work: exact_typed loads fresh rules only when it encounters a typed descriptor, while literal coverage still performs its independent fresh Clock/source check; replay uses intent/terminal cardinality because existing insertion guards enforce terminal⊆intents with no removals. No new validation/result cache, replay removal, margin/cap relaxation or authority/economic change. The manifest source pin is updated; message/role/account derivations and program sources retain their behavior.
Validation is **42 unique passing groups across two runs, not one clean 42-group run**: the initial suite passed 41/42 in 133.762 s (134.190 s process). One new assertion expected deploymentMissing when a two-typed-account case first reached proposalMissing. The test now isolates each missing fact; that one affected method passed in 0.387 s (0.566 s process), with product bytes unchanged. Both executed test versions/failure remain. All 40 relevant regressions plus the two new groups are covered; unchanged four Node groups/build/runtime/949-message audit are reused. Separate source/actual reviews and nullable CLI pass, with zero Python network/native-backend attempts.
A single fresh source-bound fixture contains Buffer create+936 Writes: 7,497 records, 4,521,077,406 evidence bytes and 24,556,935 journal bytes including lock. Read-only replay measures **12.551 s** (15.004 s process); this is not an identical-byte before/after comparison with older fixtures. The canonical bootstrap controller path then measures PREPARE 32.654 s, fake SIGN 65.156 s and SEND 56.159 s; **153.969 s total, 118.213 s from original quote to fake dispatch, with eleven full replays on that critical path**. The three actions share module caches in one fresh process; this is one observation, not OS-cold or a per-CLI-process bound. An additional denied live promotion is timed separately and leaves no append.
**Measurement seams:** six ordered signer slots contain public NON-signature markers; both the signer callback and check_signed crypto/trace gate are explicit fakes. Public I/O/heights/Clock/finality are synthetic. Actual canonical messages/roles, all 57 prestate accounts, 14 rents, source/raw checks, durable journals and final lifetime/auth guards are consumed. Native signer and real crypto/trace-gate costs, actual Clock/block-height progression and inclusion are unmeasured; no wall-time-to-height conversion, real headroom, native bootstrap or full-949 claim follows. Bulk history construction bypasses append/crypto/per-file production fsync; measured replay bodies run unchanged through a timing wrapper. All retained file bytes and final 7,503-record chain are root-verified/fsynced after timing. Bootstrap is only marked SUBMITTED in the fake transport, not recovered; twelve canonical packets remain unreconciled. Minimal RPC metadata/retries/full evidence bounds remain explicit limitations.
**Next blocker/completion condition:** reduce the eleven postquote/pre-dispatch full replays through a separately proved change preserving fresh dependency/source/raw/account/authority/auth/lifetime and at-most-once/HOLD protections, then demonstrate the complete supported schedule, remaining twelve packets and exact resources/funding/evidence sufficiency before final independent readiness. Native key control, actual signer/checker costs and permanent lost-response/expired-authorization HOLD remain OPEN. October 21 observations/prices and D-051 remain historical, unchanged. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** No real keys/private reads/signing, simulation/RPC/send, funds, authority, deployment or Mainnet action. D-049 exact final live authorization remains mandatory. Integration only; main b7e30b2/protected Task 2.3 3677fee unchanged; preserve 2 GiB.

**Retained technical checkpoint — original lifetime and authorization checked after durable intent (2026-10-23 Europe/Warsaw).**
SEND now repeats the original blockhash validity/remaining-height checks after the complete INTENT replay/fsync, and checks the exact current authorization immediately before the single send call. The post-intent context floor dominates the accepted prestate; height cannot regress from either prepared or preflight height. Captured original expiry/margin remain fixed, while legacy packets retain exact latest-hash/expiry equality. Existing genesis/version, fees, every account/authority predicate, rents and all source/raw-evidence checks remain. Packing at most 20 preflight methods into four batches leaves one three-method post-intent check and one send: the existing six-query/five-method bounds stay unchanged, including all fourteen rent sizes.
Root passes **37/37 focused Python groups first execution** (two new plus 35 relevant regressions; process 139.470 s), the nullable CLI and separate source/actual review. New cases consume the actual durable append before advancing synthetic height, invalidating the original hash or expiring authorization. Each refuses send, retains one unresolved original INTENT/reservation, blocks resend/reprepare and permits inspection. The positive full-host case checks all fourteen rents and exact batches 5/5/5/5/3/1. Historical signatures and explicit synthetic ELF/account/message/transport seams prove offline guard consumption, not native signing or deployment. A late malformed/expired read can now leave an INTENT on hold; it must never be silently repaired or renewed.
One prior-source read-only profile reuses the unchanged 7,499-record synthetic prefix: 20.717 s profiled replay / 22.425 s process, with 6,559 fresh rule loads and 72,149 primary-source checks. Rule loading is 9.413 s cumulative, including 7.142 s source verification; these overlap and must not be added. Profiling overhead makes this attribution only, not a new latency baseline. The exact tail and journal metadata remain unchanged, with zero network/child/mutation attempts. No verification/result cache was added; no new speedup is claimed and old source-bound receipts are not rebound to this correction.
**Next blocker/completion condition:** demonstrate the complete preparation→SIGN→SEND schedule within the original lifetime and unchanged margins, including remaining twelve packets, exact phase-time resources/funding and evidence capacity/retries, then final independent readiness. Native reader/key control and lost-response/expired-authorization permanent HOLD remain OPEN. Unchanged Node/backend, selected 949-message audit, build/runtime, October 21 observations and D-051 are reused without refresh. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** No real keys/private reads/signing, simulation/RPC/send, funds, authority, deployment or Mainnet action. D-049 exact final live authorization remains mandatory. Integration only; main b7e30b2/protected Task 2.3 3677fee unchanged; preserve 2 GiB.

**Retained technical checkpoint — measured late-upload replay and compilation cost (2026-10-23 Europe/Warsaw).**
A physical offline history covers Buffer creation plus 936 Writes (937 completed phases; 12 packets remain). Its measured baseline contains 7,497 records, 4,520,729,571 evidence bytes and 24,576,627 journal bytes; physical allocation is 4,696,264,704 bytes. These are exact synthetic-prefix measurements, not full-949/retry/future-RPC bounds. Original v1 missing-ComputeBudget fixture STOP and v2 real 120-second PREPARE timeout remain preserved, including the PREPARE committed before that timeout. The fixture now uses the existing pinned native-account oracle; no product oracle changes.
The product fix caches only immutable compiled state-rule code. Every call still rereads and hashes rules source, rejects symlinks, creates fresh module globals and verifies all eleven primary sources. No state, account, authorization, Clock or raw-evidence result is cached. Root passes **35/35 focused Python groups first execution** (one new cache-boundary group plus 34 relevant regressions; suite 107.583 s / process 107.925 s) and the nullable CLI. Separate source/actual reviews pass; network/native-backend guards record zero attempts.
At this prefix, replay improves 50.037→16.447 s and append 45.048→15.366 s. Actual offline captured PREPARE completes in **52.815 s**, including **30.398 s after the injected blockhash response**, versus the preserved 120-second baseline timeout. Each version has one observation in a fresh Python process, not an OS-cold claim; the loader initializes compiled rules before the stage timer, and whole-process times are retained. Buffer/image caches start empty. Synthetic bulk construction bypasses append/crypto/per-file production fsync; measured replay/append/evidence scan/operate are unpatched. Public non-signature markers, synthetic Clock/status/finality and minimal RPC metadata prove no native signatures, bootstrap, consensus or real lifetime margin. All retained fixture bytes were independently inventoried and root-verified/fsynced after measurement.
**Next blocker/completion condition:** demonstrate the complete preparation→SIGN→SEND lifetime/resource/funding schedule without reducing margins or security checks, account for the remaining 12 packets, ordinary RPC metadata/retries and evidence capacity, then obtain final independent readiness. The measured 30.398-second postquote work remains a concrete scheduling gap. Native reader/key-control and lost-original-response/expired-authorization permanent HOLD remain OPEN. Unchanged four Node groups, selected 949-message audit, build/runtime, October 21 public observations and D-051 reconciliation are reused without refresh. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** No keys/private reads, real signing, simulation/RPC/send, funds, authority, deployment or Mainnet operation. D-049 exact completed-package live authorization remains mandatory. Integration only; main b7e30b2 / protected Task 2.3 3677fee unchanged; preserve 2 GiB.

**Retained technical checkpoint — captured original transaction lifetimes (2026-10-23 Europe/Warsaw).**
Existing PREPARE can capture original blockhash/expiry, per-message fees and current height into exclusive raw evidence. Initial strict unsigned decoding, an exact 32-byte blockhash replacement and semantic equality preserve all other message bytes. The existing PREPARE record binds quote/source/authorization/parent/predecessor/ordered messages; replay verifies raw receipts and advances context floors. SEND accepts a still-valid original hash after latest advances only with this bound quote. The newer hash cannot extend original expiry; legacy preparations retain exact-latest equality. Capture batches are at most 23, preserving six HTTP queries/five calls and existing record/storage limits; no extra per-packet record.
Root passes **34/34 focused Python groups first execution** (six new plus 28 relevant regressions), suite 112.110 s / process 112.485 s, and the nullable CLI. Python network and real signer-child guards record zero attempts. Positive cases use injected public responses, historical signatures and explicit synthetic full-host ELF/account/message seams. Separate source/actual reviews pass. The unchanged four Node backend groups and selected 949-message/role/cashflow, build/runtime and October 21 public observations are reused, not rerun or refreshed. No actual quote capture, native signing/private read or live operation occurred.
This closes the original-lifetime binding/usability defect, not whole-upload timing or complete resource/funding/evidence sufficiency. Static no-retry records remain 7598/8192; retained Buffer payload components total 4,465,798,272 bytes across 936 writes, not a complete serialized or retry bound. Cumulative replay/scanning still needs practical late-upload measurements. Native reader/key-control execution and original-response/expired-authorization HOLD limitations remain OPEN. Next measure and close practical upload/evidence/lifetime scheduling and exact phase-time resources/funding, then separate final readiness. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 exact completed-package live authorization remains mandatory. Integration only; main b7e30b2 / protected Task 2.3 3677fee unchanged; preserve 2 GiB.

**Retained technical checkpoint — future signer backend and controlled invocation (2026-10-23 Europe/Warsaw).**
SIGN implements a fixed pinned Node backend behind an explicit independent live-sign flag and strict launcher receipt v2 binding source/profile hashes. One durable request/attempt precedes possible key access; verified complete output uses the existing atomic IMPORT. The backend enforces the accepted Testnet signer universe, exact unsigned messages/roles, secure explicitly mapped files and every output signature. A full-six profile stays immutable across phases while only currently required keys are opened. No wallet discovery, private-path journal entries or raw child diagnostics; the controlled child disables core dumps. V1 cannot invoke this backend, and injected signing history cannot become live transport.
Root passes **28/28 Python groups and 4/4 Node groups in separate first executions**, process durations 78.735 s / 9.253 s; two CLI guards pass. Existing signatures and explicit fake subprocess/reader/key/sign callbacks are used. Native signing, key generation/derivation/import, private-file opens and network counters are zero. The full-host ELF/message/lifetime seams remain synthetic. Separate source and actual reviews pass; no Bank/build or unchanged application suite is rerun. The unchanged selected 949-message/role/balance audit, October 21 state/prices and D-051 are retained, not refreshed.
**Native reader/key-match/sign execution and current key control remain UNEXECUTED / OPEN.** An unavailable original signer response or expired original authorization can leave a permanent hold; no automatic retry, replacement, renewal or repair is implemented. Static no-retry accounting gives 7598/8192 records and 594 remaining, excluding an optional manual HANDOFF; this is not practical whole-upload/expiry/retry/evidence proof. Next close phase-time resources/funding/lifetimes and practical upload/evidence scheduling, account explicitly for native-control and hold/recovery gaps, and complete separate readiness review. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** No real profile/keys were read or created, no signatures generated, no simulation/RPC/send/funds/authority/deployment/Mainnet action. D-049 final exact live authorization remains mandatory. Integration only; main b7e30b2 / protected Task 2.3 3677fee unchanged after D-053; preserve 2 GiB. See [operator evidence](PIV1_TESTNET_RELEASE_OPERATOR.json).

**Retained publication checkpoint — founder-authorized main update (2026-10-23 Europe/Warsaw).**
D-053 authorizes normal fast-forward publication of the seven reviewed commits after main e2bb2a3 through integration 3b79bb3, plus this separately reviewed documentation checkpoint. The root/CLI/program/test READMEs and current guidance reflect the reviewed final state. Git refs and the publication receipt record the resulting common main/integration identity; protected Task 2.3 stays 3677fee. Earlier integration-only/main-e2bb2a3 notes below retain their historical scopes. Subsequent development returns to integration-only publication unless separately authorized.
Publication checks reuse unchanged source/actual-review evidence, including the latest 21/21 focused groups; prior 31-group provenance and failed runs remain preserved. No code, dependency, artifact, accepted economics or historical measurements change in this documentation checkpoint; no test/build/Bank/SBF or chain-state/price refresh is repeated. All twelve cumulative non-documentation paths match their final reviewed source pins.
**M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** Actual signer backend/control, phase-time resources/funding/lifetimes, practical upload/evidence scheduling and final readiness remain open. D-049 separate exact completed-package live authorization stays mandatory; no new keys/private reads/signing/simulation/send/funds/authority/deployment/Mainnet operation is authorized or performed. This is main publication, not broader founder acceptance. Preserve 2 GiB. See [D-053](PIV1_DECISIONS.md#d-053--confirmed--founder-authorized-main-publication-of-reviewed-m5-continuation).

**Retained technical checkpoint — durable exact signer requests and responses (2026-10-23 Europe/Warsaw).**
HANDOFF now durably binds Testnet/genesis, operator source and predecessor, parent/manifest/seal, launcher authorization, PREPARE record identities, exact messages and ordered signers. INSPECT recovers lost public output. Strict IMPORT consumes the complete ordered response atomically; reprepare, reseal, replacement requests, changed/expired authorization and UNKNOWN prevent stale advancement. Canonical full mode refuses legacy list imports; SEND and intent replay retain the same authorization binding. Existing pinned checks verify every signature at import and before SEND; replay rederives linkage and metadata without repeating historical cryptographic checks.
Root passes **21/21 focused groups first run** (eight new, twelve operator regressions, one adapted full-account case), in 73.188 s (runner), 73.512 s (whole process); separate source and actual reviews pass. Python connection/DNS denial records zero attempts. Only historical public signatures are used; synthetic full-host ELF/account/template/lifetime seams remain explicit. The unchanged 949-message/role/balance audit and prior runtime/build/application evidence are reused, not rerun. October 21 public state/prices and D-051 remain historical.
**Actual signer backend/key control remain OPEN; no signer was invoked.** Next implement that bounded backend, then close phase-time resources/funding/lifetimes and practical whole-upload/evidence scheduling, followed by final independent readiness. No private/key reads, new keys, signing, simulation, RPC/send, funds, authority, deployment or Mainnet operation. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 final exact live authorization remains mandatory. Integration only; main e2bb2a3 / protected Task 2.3 3677fee unchanged; preserve 2 GiB. See [operator evidence](PIV1_TESTNET_RELEASE_OPERATOR.json).

**Retained checkpoint — canonical startup manifest and mandatory phase coverage (2026-10-23 Europe/Warsaw).**
The selected startup adapter constructs all 949 ordered descriptors from the pinned public profile and selected ELF, and the existing controller consumes source-derived PRE/POST predicates. Each loader Write requires ten relevant accounts; every other phase, including each Squads vote, requires all 57. Exact messages/signers, actor fees/rents/refunds, complete Buffer progress, external images/authorities/features, Squads storage/indices/approvals, ALT, zero principal/pending/yield and the four prior typed rules are enforced. Full mode rejects Clock regressions, changed versions/rents and ambiguous heartbeat periods. Partial legacy manifests cannot reach actual fixed-origin transport. No caller account map or readiness flag replaces these predicates.
**Validation comprises 31 unique groups across retained and corrected runs, not one clean 31-group run:** initial 28/30 (20 prior groups plus eight new) exposed the mandatory 1,106,125-byte external image above old 1-MiB bounds and an all-zero fixture assumption. A narrowly selected complete-image path fixes that product defect, with old collector/checker limits and sources unchanged. Recovery verifies a complete 57-account snapshot after the bounded 56-account signature proof and binds both exclusive raw receipts during replay. Corrected tests passed 10/11; the remaining 5,000-lamport expected-value typo was corrected and its one method passed. Both failed runs/executed bytes remain. Separate source and actual reviews pass. Root's retained real-image audit matches all 949 masked messages/roles and actor-balance rows; actual manifest/CREATE record are 3,415,550/3,416,041 bytes, reopen 1.130s. Constructor/template/formula equality justifies reusing that audit after the size fix. Local raw storage formulas also match retained Bank bytes. No Bank/build or unchanged application suite is rerun. Host signature/template/image/account seams and synthetic anchor0/lifetimes are explicit; no actual startup, signer control or real Clock selection follows.
**Zero new Solana RPC, signing, simulation, send, keys/private wallet reads, funds, authority, deployment or Mainnet action.** October21 public state/prices, ELF/runtime and D-051 reconciliation are retained, not refreshed. The shared source is excluded from startup spending; historical fees and the proposed-only future namespace remain separate. **Next blocker/completion condition:** integrate the controlled signer handoff/response for exact canonical prepared packets, then demonstrate phase-time resources/funding/lifetimes and practical whole-upload/evidence scheduling within the existing bounds. Complete final independent readiness before presenting the exact live package. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 separate completed-package authorization remains mandatory; integration only, main `e2bb2a3` and protected Task2.3 `3677fee` unchanged; preserve 2 GiB. See [current manifest continuation evidence](PIV1_TESTNET_RELEASE_OPERATOR.json).

**Retained checkpoint — consumed startup runtime state rules (2026-10-21 Europe/Warsaw).**
The concrete four-field oracle blocker is closed within the declared typed subset: ProgramData inclusion slot/full selected ELF/vault authority, all sixteen initialized account bytes with sealed Config anchor, causal Squads Proposal timestamps/approval prefixes, and guardian0 heartbeat activity. SEND/RECOVER consume these source-pinned rules; immutable intent/terminal facts and raw Clock windows are checked again during replay. Changed rent quotes or ambiguous KIF periods stop; exact old account expectations and UNKNOWN protections remain intact. No generic masks or nullable security oracles are added.
Root passes **20/20 focused groups** (eight new plus twelve relevant unchanged operator regressions), first suite execution in 48.579s, and the corrected nullable CLI. Root's initial literal-null CLI input correctly refused `object_fields`; both that driver mistake and the corrected four-field request are retained. Separate source review passed before execution. Independent comparison reuses the old positive Bank trace: full selected ProgramData, sixteen literal targets, six Proposal stages and eighteen heartbeat-state accounts, plus three exact anchor/ELF/slot refusals. No Bank/build or unchanged application suite is rerun. Synthetic signed-transfer/ELF-seam operator tests prove rule consumption, not a native bootstrap. The nonzero sealed-anchor host case is synthetic; the real anchor remains null.
Three public GitHub GETs recover missing Squads files at the already pinned revision, matching retained SHA256 and Git blob identities. **Zero new Solana RPC, real operator transport or Python blocked network attempts.** Retained public prices/state, local runtime and D-051 funding reconciliation are not refreshed. No private keys, new keys, signing, simulation, real send, funds, authority, deployment or Mainnet action occurred. Historical fees and the proposed-only future fee namespace remain separate.
**Next concrete blocker/completion condition:** assemble the exact P0..P7 manifest with mandatory message/account/authority coverage and demonstrate that the controller consumes every required predicate. Actual signer/control integration, phase-time resource/funding/lifetime checks, practical upload scheduling and final separate readiness review remain open. No omitted account or null oracle may close these gaps. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 final completed-package authorization remains mandatory; integration only, main `e2bb2a3` and protected Task2.3 `3677fee` unchanged. Preserve 2 GiB. See [current operator continuation evidence](PIV1_TESTNET_RELEASE_OPERATOR.json).

**Retained checkpoint — reusable release operator validated offline (2026-10-21 Europe/Warsaw).**
Resumed exact paused drafts from `2431dad`, preserving originals and handoffs. Root passes **12/12 focused operator tests** in 42.431s and one nullable CLI check under Python socket denial (zero blocked attempts, zero actual RPC/HTTP/signing/send). The first run had one pass/11 errors in a new synthetic parent fixture; its extra metadata violated the unchanged strict checker schema. That failed run and executed bytes remain preserved; only the fixture changed before the passing run. No old suite/build/runtime was rerun.
The operator enforces exact unsigned/signed message linkage, durable one-send intent, UNKNOWN blocking, original-signature read-only recovery after authorization expiry, unique retained evidence attempts and same-parent PROFILE/SEAL lineage. The positive host case binds nine actual sealed planner packets, prepares the first and reopens; it is not a real Clock capture or public initialization. It has no wallet reader or signer implementation. Live actions still need the future exact launcher-bound receipt and explicit transport flag; no current receipt exists.
Historical fees/caps remain immutable and separate from a **PROPOSED ONLY** future 4,815,000-lamport fee namespace; new counters start at zero and no consumed scope is renewed. Evidence has an 8-GiB aggregate ceiling, 256-MiB action envelope and 2-GiB free-space floor. These and the 949-descriptor/8192-record limits are bounds, not proof of complete upload throughput or retry capacity. The earlier 39-read public preflight, selected ELF/local runtime and D-051 faucet reconciliation are retained, not refreshed or replayed.
**Release blockers remain:** source-derived runtime state rules for Config anchor, ProgramData deployment slot, Proposal timestamp and heartbeat activity; mandatory account/authority coverage and exact P0..P7 manifest; actual signer integration/control and phase-time resources/lifetimes/upload scheduling; final independent readiness review. Null/omitted oracles and generic masks are not permitted shortcuts. Next implement those startup-specific state/phase adapters using the retained literal source oracles, reusing unchanged passing tests.
**M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** No new private wallet reads, keys, signing, simulation, real send, funds, authority, deployment or Mainnet occurred; stopped drafts untouched. D-049 final authorization remains mandatory. Reviewed integration only; main `e2bb2a3` and protected Task2.3 `3677fee` unchanged. See [operator evidence](PIV1_TESTNET_RELEASE_OPERATOR.json).

**Paused work in progress — M5 release operator (2026-10-21 Europe/Warsaw).**
The founder needs to stop for the night. Clean takeover was `ca84d4f` on integration; main remains `e2bb2a3`, protected Task2.3 `3677fee`. D-052 prioritizes closing concrete release blockers, reusing unchanged evidence, GPT-6.1 Sol High for bounded routine delegation and proportionate separate review. No new live authorization follows. The D-051 faucet reconciliation is complete; do not redo it or silently rebind its historical STOP.
Root reused the reviewed public observer and raw audit (only output path/invocation contract changed): **39 read-only RPC requests / seven HTTP calls**, 49 primary accounts at454988778 plus9 dependencies,25 expected absences, unchanged four external images/authorities/node4.4.0-beta.1, Squads6/4/timelock0/indices0 and exactALT16. Fresh15 sizing fees/rents preserve projected949-packet fees4,815,000 and H2 required4,594,387,560 including one650,240 residual; headroom102,076,760. Source138,763,968,087 is shared external funding. These are recorded observations, not executable packets/future prices/control or readiness. Exact selected ELF hash matches; old builds/runtime/tests are reused, not rerun. Root resource reader v1 rejected its own wrong opcode premise; corrected v2 decodes actual heap/CU/loaded requests and preserves runtime-default rows. Both records remain.
**Operator is an unintegrated, unfrozen draft; no source-review PASS, tests, signing or send execution occurred.** One writer and separate reviewer were explicitly configured GPT-6.1 Sol High. Their source/handoffs/public receipts are preserved under `/tmp/piv1-m5-release-operator-20261021-a` and the durable public backup `/home/jerem/piv1-pilot-checkpoints/m5-release-operator-20261021-a`. Read both pause handoffs and verify actual hashes before resuming; do not restart or present reported static fixes as executed validation.
Specific blocker/completion condition: finish the actual immutable-message→signer-handoff→durable single-send intent→fixed-origin confirmation/recovery workflow, with UNKNOWN blocking all dependent actions, source-pinned parent/seal/Clock-before-votes binding and exact ledger checks. Complete separate source review, then only focused proportionate offline tests. Exact runtime-derived state expectations (Config anchor, ProgramData deployment slot, Proposal timestamp, heartbeat activity), mandatory account coverage and a separately proposed future fee-budget namespace remain unresolved; null or omitted security oracles are not a shortcut. An old exhausted historical cap is not renewed. No additional validation matrix, auxiliary layer or old-suite rerun is planned.
**M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** No new keys/private wallet reads/signing/simulation/send/funds/authority/deployment/Mainnet or stopped-draft access occurred. Finish the concrete blockers and independent readiness review; only then STOP with the concise exact deployment/cost/authority/risk/founder-authorization package. D-049 remains binding; no main publication is authorized here. Preserve2GiB.

**Source funding clarification — D-051 (2026-10-21 Europe/Warsaw).**
The founder identifies 4WK as a shared operational Testnet wallet regularly replenished from the faucet for PIV1/other projects. Root reads 7 public RPC requests/two HTTPS batches and verifies two 64-byte signatures on 267-byte legacy transactions plus two tamper refusals: external credits 5 SOL + 5 SOL at 454930106/454930140 (02:06:06/02:06:14 UTC,04:06 project time) reconcile128,763,968,087→133,763,968,087→138,763,968,087lamports. Fresh finalized 454985153 confirms the same final balance. The external sender pays both 5,495 fees; 4WK signs neither. Faucet/operator attribution is founder testimony; raw transfer proof is public.
This specific +10 SOL difference is **RECONCILED EXTERNAL WALLET FUNDING**, unrelated to PIV1 principal/pending contributions/yield, not an unexplained protocol anomaly or spending authority. Preserve original STOP/expectations/raw records/journals unchanged; do not silently rebind or positive-rerun. A shared source needs fresh contextual sufficiency and exact scoped debit/fee checks for future authorized actions, not an indefinite whole-wallet balance lock; strict protocol custody/security checks remain intact. No executable/product tests/build or old-suite rerun; no new private/key/sign/simulation/send/funds/authority/deployment/Mainnet. Only source history/balance was refreshed.
M4 remains **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**; M5/public **NOT READY / NO LIVE TRIGGER**. D-049 separate final live authorization remains mandatory; D-050 publication is complete and this task is integration only. Next controlled sequence/status controller and final readiness package; preserve 2 GiB. See [source reconciliation](PIV1_TESTNET_EXTERNAL_SOURCE_RECONCILIATION.md).

**Current checkpoint — composed governance and Clock readbacks (2026-10-21 Europe/Warsaw).**
D-049 preparation continues; D-050 main publication is complete at e2bb2a3. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** Separate explicit completed-package authorization remains mandatory before live operations; consumed scopes/stopped drafts stay untouched.
One bounded writer and separate source review add a composed fixed-origin Squads/Clock collector. Root passes **12/12 new focused tests**, five CLI checks (including the expected synthetic-live guard refusal) and six independent response replays (2 positives/4 exact refusals, **11 injected HTTP calls / zero actual network or blocked attempts**). Seven network-denial launch audits pass. Root verifies77 artifact hashes, both raw snapshots, checked-i64 delay3600 at3700-100 and refusal at3699-100. The seven parent files/tail and historical5000-lamport ledger remain unchanged.
Code checks official genesis then one finalized four-account snapshot and feeds actual normalized bytes to the pinned storage verifier; fresh Clock context/slot must dominate caller/seal floors. Timing arithmetic is separate from release/eligibility/auth flags, which stay false. Null requests import no helpers; the pre-freeze reader defect/correction is preserved and first executed v1 passes. Output cannot enter the parent; exclusive evidence is capped40MiB with2GiB reserve.
No actual TLS/chain refresh, private wallet keys/new keys/signing/simulation/send/funds/authority/deployment/Mainnet/build/Bank/SBF or old-suite rerun. Prior artifact/runtime/prices/+10SOL source mismatch are retained, not refreshed/rebound. No old executable, economic rule/dependency/ELF or four selected package sections changes. Real anchor/test amounts remain null. Causal storage-before-votes, vote signatures, controlled successor/sign/send and complete oracle/resources/lifetimes/capacity remain open.
Next implement controlled phase/status/ledger continuation and the final bounded package. Integration only; main e2bb2a3/protected3677fee; preserve2GiB. See [readback evidence](PIV1_TESTNET_GOVERNANCE_READBACK.json).

**Retained publication checkpoint — founder-authorized main update including READMEs (2026-10-21).**
D-050 authorizes normal fast-forward main publication of the **25 reviewed commits after 824342d through 5663d68**, plus this separately reviewed documentation checkpoint. Git and `/tmp/piv1-main-publication-20261021-a/publication.json` record the actual final main/integration identity; protected Task 2.3 stays 3677fee. Earlier integration-only/main824342d statements below retain their historical scope.
Root/CLI READMEs reflect the current preparation; program/test READMEs link to the canonical current state while preserving historical test/acceptance scopes. This task changes documentation only; prior implementation/tests/runtime/chain observations are retained, not rerun/refreshed. Review bindings, ancestry, README links, selected sections, hooks/workflows, sensitive/generated-file checks and the 2-GiB reserve are publication gates.
**M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** Main publication is not deployment, economic or broader functional acceptance. D-049 still requires separate exact completed-package live authorization; stopped operations/drafts and consumed scopes remain untouched. No new keys/private wallet reads/signing/simulation/send/funds/authority/deployment/Mainnet/build/Bank/SBF. Next continue controlled readbacks/operator and final readiness work on integration; future main publication needs separate authority.

See [D-050](PIV1_DECISIONS.md#d-050--confirmed--founder-authorized-main-publication-including-readmes).

**Retained technical checkpoint — read-only initializer storage binding (2026-10-21 Europe/Warsaw).**
D-049 A/B remain narrowly confirmed; M4 stays **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**. Preparation only: **PUBLIC NOT READY / READINESS UNMET / NO LIVE TRIGGER**. Separate completed-package authorization is required before any new live operation; stopped drafts and consumed scopes stay untouched.
One bounded writer and separate source review add a read-only three-account Squads gate. Root passes **13/13 new focused tests**, template/nullable commands and **8 snapshot CLI checks** (2 positives/6 exact expected refusals). Tests reject all 1,548 transaction prefix truncations and XOR1 changes at all 1,548 byte positions. Root raw audit binds Borsh 1,548-byte storage to native 315 / compact 1,447 bytes and 34 ordered roles, with PRE Active/no votes and POST Approved/exact selected four.
The existing stable lock/CAS and pinned seal rederivation preserve all seven parent files and inherited historical 5,000-lamport ledger. No new fees/cap/child journal. Multisig/Proposal dirty allocation tails and variable Option offsets remain valid. Each positive gate uses three pinned Node helpers. Timestamp100/index73/large context and 1-lamport raw accounts are synthetic, not real anchor, rent or funding proof.
This closes supplied-byte comparison only. Collection/freshness, inspection-before-votes, vote signatures, timelock release, controlled successor/sign/send and full oracle/resources/lifetimes/capacity remain open. No prior executable, production/economics/dependency/toolchain/ELF or four D-049 selected sections change. No new RPC/private wallet keys/keys/signing/simulation/send/funds/authority/deployment/Mainnet/build/Bank/SBF; old suites and the +10SOL source mismatch are retained, not rerun/refreshed/rebound.
Next connect exact storage readbacks and controlled continuation before final readiness. Integration only; main824342d/protected3677fee; reserve2GiB. See [storage evidence](PIV1_TESTNET_INITIALIZER_STORAGE_BINDING.json).

**Retained checkpoint — offline durable Clock and initializer binding (2026-10-21 Europe/Warsaw).**
D-049 A/B remain confirmed within their exact scopes; M4 is **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**. Preparation only: **PUBLIC NOT READY / READINESS UNMET / NO LIVE TRIGGER**. Separate explicit completed-package authorization remains mandatory before any new live operation; stopped operations/drafts and consumed scopes stay untouched.
Root passes **23/23 focused tests** (13 necessary journal regressions and 10 new Clock tests), nullable CLI and **14 standalone CLI operations** with 8 expected accepts/6 expected refusals. One synthetic complete parent commits PROFILE before Clock and terminal SEAL; root verifies six immutable records, native 315 / compact 1,447 bytes, 34 ordered roles and 9 unsigned packets / 16 zero slots against an independent retained oracle. Timestamp 100/large slots are synthetic; the real selected anchor stays null. Parent 5,000 lamports are historical fees; zero new fees/RPC.
PROFILE durably freezes the exact anchor-null manifest and fee ledger; raw 40-byte Clock supplies only the anchor for actual pinned planner bytes/roles. Same lock/CAS/fsync and rederivation block stale Clock, ordinary appends, reprofile and recapture. A v1 final-slot availability finding was fixed before first execution; snapshots/HOLD remain retained. Generic parent hash labels do not prove founder-profile acceptance. Nonnegative Clock anchors are the utility subset; native signed-i64 support is unchanged.
This closes only local declaration/byte/seal linkage. Real Clock capture/freshness, storage/readback/votes, controlled post-seal successor/signing/send, full oracle/resources/lifetimes/capacity and final readiness remain open. Production/economics/dependencies/toolchains/ELF and four selected D-049 sections are unchanged; only the prior journal executable is extended. No new private keys/keys/signing/simulation/send, funds/authority/deployment/Mainnet, Bank/SBF/build or old application-suite rerun. Prior actual source +10 SOL mismatch and wider observations are retained, not refreshed/rebound.
Next build the controlled post-seal successor/operator with exact payload and ledger linkage before the final bounded package. Integration only; main 824342d / protected 3677fee; preserve 2 GiB. See [Clock binding evidence](PIV1_TESTNET_CLOCK_INITIALIZER_BINDING.json).

**Retained checkpoint — durable public journal and linked segments (2026-10-21 Europe/Warsaw).**
D-049 A/B remain confirmed within their exact scopes; M4 is **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**. Preparation only: **PUBLIC NOT READY / READINESS UNMET / NO LIVE TRIGGER**. Separate explicit completed-package authorization is required before any new live operation; stopped operations/drafts and consumed scopes remain untouched.
One bounded writer and separate source review add an offline durable public journal. Root passes **13/13 focused tests**, nullable CLI with no created journal, and **18 standalone journal CLI commands** across separate processes. Three retrospective segments preserve 3 old packets/5 historical signatures/9 synthetic events and 25,000 historical fees; **zero new fees**. Independent root audits 15 immutable records. The prior actual source +10 SOL/unknown-provenance poststate mismatch is rejected again offline without changing its expectations, accepted tail or bytes; no current-state positive rerun or RPC occurs.
Records persist with exclusive owner/mode/lock/CAS/fsync checks; actual pinned-checker replay enforces global freeze/cap, replay, fees and successful-slot linkage. UNKNOWN blocks dependent segments. Partial/uncertain writes fail closed without repair/retry/adoption. Caller receipts/local hashes are not authenticated history, consensus proofs or privileged-host rollback protection; stored submission labels prove no send. Bounds: 32 segments / 1024 records / 16 MiB combined checker input / 64 MiB journal do not prove the whole 949-packet controller.
The semantic Clock boundary remains **OPEN**: no real anchor selection or raw 40-byte Clock→native 315-byte/compact/roles/storage/vote binding; null→anchor relabeling is rejected. Production/economics/old executables/dependencies/toolchains/ELF and four D-049 selected sections remain unchanged. No new RPC/private keys/new keys/signing/simulation/send, fees/funds/authority/deployment/Mainnet, Bank/SBF/build or old suite rerun. Prior chain/prices/runtime observations and source mismatch are retained, not refreshed.
Next implement explicit durable Clock pre→post linkage and payload binding, then controlled operator/full oracle/resources/lifetimes/capacity/final package and separate readiness review. Integration only; main 824342d / protected 3677fee; preserve 2 GiB. See [journal evidence](PIV1_TESTNET_STARTUP_PUBLIC_JOURNAL.json).

**Retained checkpoint — read-only public reconciliation collection (2026-10-21 Europe/Warsaw).**
D-049 A/B remain confirmed within their exact scopes; M4 is **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**. Preparation only: **PUBLIC NOT READY / READINESS UNMET / NO LIVE TRIGGER**. Separate explicit authorization of the completed exact bounded package is required before any new live operation; stopped drafts and consumed scopes remain untouched.
One bounded writer and separate source review add a fixed-origin public Testnet collector and exclusive raw-evidence storage. Root passes **12/12 focused offline tests**, template and nullable validation. One actual collection succeeds with **6 read-only RPC requests / 4 HTTP calls**, no retries/errors: original ALT extension finalized at454845694, four current accounts at454937310, two historical signatures independently verified. The old blockhash is now invalid; that does not undo historical inclusion.
The composed checker actually **STOPPED / poststate_mismatch / exit1**: source4WK is138,763,968,087 versus retained128,763,968,087 lamports, a+10SOL difference of unknown provenance. H2/G0/ALT match. No expectation is rebound, positive rerun or funding/control conclusion made. This STOP remains evidence; collection success is not whole-package success. Four static v1 findings were fixed before first execution; v1 remains preserved.
TLS-origin/current subset evidence is not a consensus proof, inclusion-time poststate, complete state oracle or durable submission journal. Production/economics/old executables/dependencies/toolchains/ELF and four D-049 selected sections remain unchanged. No private keys/new keys/signing/simulation/send, new fees/funds/authority/deployment/Mainnet, Bank/SBF/build or old suite rerun. Prior wider preflight, prices and runtime evidence are retained, not refreshed.
Next close exclusive durable journal/segment linkage, Clock-before-storage binding, controlled operator and exact resource/lifetime/cap/state-oracle package gaps; retain the current mismatch and require separate final readiness review. Integration only; main824342d/protected3677fee; reserve2GiB. See [collector evidence](PIV1_TESTNET_PUBLIC_RECONCILIATION_COLLECTION.json).

**Retained checkpoint — bounded public signature and reconciliation checks (2026-10-21 Europe/Warsaw).**
D-049 A/B remain confirmed only within their exact scopes. M4 stays **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**; stopped operations/drafts and consumed scopes remain untouched. Preparation only: **PUBLIC NOT READY / READINESS UNMET / NO LIVE TRIGGER**. Separate explicit authorization of the completed exact bounded package is required before any new live operation.
One writer and separate source/actual reviews add a pure public checker, portable 7,711-byte fixture, tests and nullable example; CLI README preserves its entire 72,046-byte prefix. Root passes one focused suite, **13/13 groups**, plus six standalone CLI commands. All five historical public signatures verify; 80 generated corruptions, all 65,536 u16 encodings, truncation/ALT/u64/i64/fees/frozen-state/UNKNOWN/chronology guards are covered. Actual complete CLI checks three old packets/five signatures/nine synthetic retrospective events and 26 retained account records; 25,000 lamports are historical fees, **zero new fees**. UNKNOWN and altered signatures STOP as intended; independent Python verifies five historical signatures and five tamper rejections.
Three v1 static findings were corrected before the first execution; v1 sources remain preserved. New code verifies supplied bytes/declared subsets only and always reports authorization/readiness/authenticity/persistence false. It does not provide authenticated collection, durable exclusive journals/segment linkage, a Clock-freeze controller, signing/send or complete state-oracle coverage; no real-signed v0 positive fixture is claimed.
Production/economics/old executables/dependencies/toolchains/ELF and all four D-049 selected sections are unchanged. No RPC, private keys/new keys/signing/simulation/send, funds/authority/deployment/Mainnet, Bank/SBF/build or old suite rerun. Prior public snapshots/budgets/runtime evidence are retained, not refreshed. Next close collector/durable-linkage/controlled operator and final resource/lifetime/package gaps, then separate readiness review and the final authorization card. Integration only; main 824342d/protected 3677fee; reserve 2 GiB. See [public controls evidence](PIV1_TESTNET_STARTUP_PUBLIC_CONTROLS.json).

**Retained checkpoint — D-049 confirmations and reviewed public startup preflight (2026-10-21 Europe/Warsaw).**
A selects exact894,552-byte/e29735e1 Testnet candidate and disclosed temporary-G0 bootstrap exception; B accepts only the supported local M4 deliverable with its empirical reservation. M4 remains **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**. No stopped operation/draft or consumed scope is reopened.
The newer founder instruction requires **separate explicit authorization of the completed exact package before any new live operation**. Preparation only: **READINESS UNMET / PUBLIC NOT READY / NO LIVE TRIGGER**. D-048 does not override this gate.
Root/separate provenance checks match132 HEAD/worktree source pins, exact candidate/header and retained build receipts, without rebuilding or claiming reproducibility. Root makes39 read-only official Testnet RPC requests in7 HTTP calls:49 primary accounts at454921958,9 dependencies at454921974,14 rents and15 sizing fee quotes. Four full external images/authorities match retained profiles; node4.4.0-beta.1/feature3993424257 remains observed, not a local4.2 whole-runtime replay.
Squads six members/permissions7/threshold4/timelock0/current+stale0 and existing exact16-entry active/warm ALT pass. Program/PD/Buffers/tx1/proposal1/16targets/vault0/two recipients are absent. Shared managerFee/referrer mapping is source-supported and selected for paused startup. Real Clock anchor stays null.
Observed H2/G0=4,696,464,320/999,980,000; fresh prices preserve conditional H2 required4,594,387,560/headroom102,076,760 and4,815,000 projected fees. Only15quotes are actual;934Write fees are projections. Historical-payload/anchor0 packets remain sizing-only, not executable. Refund8,569,960 belongs to G0 only.
No new application tests/build/Bank/SBF, keys/private reads, signing/simulation/send, live funds/authority/deployment or Mainnet. Next close concrete journal/signature/status/confirmation/resume enforcement and exact final resources/lifetimes/package under bounded implementation/separate review; then present the complete package for one separate live authorization. No repeat A/B or routine technical approval question. Integration only, main824342d/protected3677fee; preserve2GiB. See [public preflight](PIV1_TESTNET_STARTUP_PREFLIGHT.json) and [preparation card](PIV1_TESTNET_STARTUP_AUTHORIZATION.md).

Historical pre-D-049 status on **2026-10-21 Europe/Warsaw**: **PREPARATION AUTHORIZED (D-039) / D-048 CONDITIONAL PERMISSION, READINESS UNMET / PUBLIC PACKAGE NOT READY / NO LIVE TRIGGER**.
M4 remains **TECHNICALLY INCOMPLETE / ONE RECORDED EVIDENCE CRITERION OPEN**.
The internal-callee-failure observation is unwaived; the rejected operation and
its drafts remain stopped. The [limited-deliverable proposal](PIV1_M4_VALIDATION_SCOPE_REVIEW.md)
was pending under D-039/D-048; D-049 now explicitly accepts only the supported deliverable with its reservation, as recorded above.

This is the single finite M5 register under [D-039](PIV1_DECISIONS.md#d-039--confirmed--m5-preparation-with-an-explicit-m4-reservation).
Baseline HEAD/main/integration was `a524cc616624f41aa54141b3ac0838edd6c0f48b`,
clean as jerem on WeatherTrader2; protected Task 2.3 remains
`3677fee97e3617ee65e2828d222008ba0952bb3e`. New reviewed work publishes only to
`integration/piv1-testnet`; D-038 grants no new main-publication authority.

## Retained absent-vault startup proof and bounded release plan

**Retained checkpoint — absent-vault startup proof and bounded release plan (2026-10-21 Europe/Warsaw).**
D-048 remains conditional: **READINESS UNMET / NO LIVE TRIGGER / PUBLIC NOT READY**. M4 stays TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; stopped operations/drafts and consumed scopes remain untouched.
One guarded locked/offline host build and one positive local Bank process pass. Root/separate audits verify 11 entries, 23 zero signature slots, 115,000 local fees, 722 evidence rows, 620 account records, 13 full maps and 46 ordered CPIs (41 initializer).
Canonical governance vault0 is absent from genesis and all 13 fresh maps, with 14 explicit absence records and no placeholder, allocation or third funding. The concrete prior separately funded-vault fixture gap closes only for this exact local profile.
All 16 literal PIV states/custody and H2/G0 cashflows remain exact. New initializer usage is 992,404 CU / 3,832,942 loaded bytes; earlier funded-vault 3,833,006 is retained, not relabeled. Local H2 final 104,027,480 excludes separately capitalized recipient fixtures; conditional all-startup H2 final 102,727,000 remains a different retained budget model.
The bounded phase plan separates two pending founder choices (exact candidate/temporary-G0 bootstrap trust; supported local M4 deliverable with reservation) from remaining dynamic preflight, precise spending scope and signing/status/confirmation controls. Neither choice is inferred, closes technical M4 or triggers live work.
No production/economic/client/dependency/toolchain/ELF change, RPC/private/key/signing/simulation/send/LIVE funds/authority/deployment or Mainnet action. Local SetAuthority is a Bank fixture operation only. All 370 retained non-checkpoint inputs and four selected package sections remain unchanged; 63 current source pins matched before preparation metadata changed.
Next resolve those genuine governance/acceptance choices and finish exact fresh package/Clock-before-storage/votes/lifetimes/resources/confirmation/readiness work under the retained mandate, without routine technical approvals. Root publishes reviewed integration only; main 824342d/protected 3677fee, reserve 2 GiB. See [bounded release plan](PIV1_TESTNET_STARTUP_RELEASE_PLAN.md).

## Retained offline Buffer upload resume

**Retained checkpoint — offline Buffer upload-resume client (2026-10-21 Europe/Warsaw).**
D-048 remains conditional: **READINESS UNMET / NO LIVE TRIGGER / PUBLIC NOT READY**. M4 OPEN_UNWAIVED and stopped operations/drafts stay untouched.
One bounded writer and separate review add a pinned public-input planner, eight host groups, nullable example and append-only CLI usage; no production/economic/dependency/toolchain/ELF change.
Root passes all eight groups plus template/null CLI (29 missing inputs, plan null). Three synthetic CLI reports retain 64/3/0 unsigned packets; root/separate raw audits verify all 67 wires/zero slots and 2,808 chunk classifications. A fourth CLI rejects the late chunk-935 conflict with no stdout.
A new host property test reconstructs all 936 writes in 15 bounded batches; this is synthetic byte replay, not a blockchain upload. Existing correct chunks remain unchanged; unknown nonzero content stops planning before any packet output.
Exact u64 lifetime margins and batches of 1..64 are explicit declarations, not authenticated freshness or throughput. Only Write packets are emitted; artifact/bootstrap trust/real Clock anchor stay unselected, and G0 Buffer mutability remains.
No RPC/private/key/signing/simulation/send/funds/build/Bank/deployment/authority action; prior runtime, 41-read budget observations and consumed scopes are retained, not rerun or renewed.
All 366 prior non-checkpoint inputs other than CLI usage remain unchanged; its 67,665-byte prefix and the four selected package sections are preserved. Root owns reviewed integration publication; main 824342d/protected 3677fee, reserve 2 GiB.
Next complete the exact artifact/bootstrap trust/version/resource/funding package, absent-vault runtime limitation, Clock-before-storage/votes and the remaining end-to-end execution/confirmation/resume controls. No routine technical approval or live trigger follows. See [upload-resume evidence](PIV1_TESTNET_UPLOAD_RESUME.json).

## Retained consolidated startup sizing and budget

**Retained checkpoint — consolidated startup sizing and conditional budget (2026-10-21 Europe/Warsaw).**
D-048 conditional permission remains **READINESS UNMET / NO LIVE TRIGGER / PUBLIC NOT READY**; M4 OPEN_UNWAIVED and stopped drafts stay untouched.
One assembly/budget run and seven host groups pass; root/separate audits verify 949 unsigned packets, 963 zero signature slots and 975 conditional rows.
Root made 41 read-only RPC requests in seven HTTP calls: 15 actual fee quotes plus 934 unquoted Write projections give 4,815,000 projected fees.
Same-H2 required envelope is 4,594,387,560 lamports including one required 650,240 residual; conditional headroom is 102,076,760. Buffer refund 8,569,960 belongs only to G0.
Two recipients remain absent; existing ALT reuse adds no rent. Absent vault 0 has no source rent predicate, but that runtime case was not proved by the prior funded local fixture.
One blockhash was valid only at the recorded freshness read; no whole-upload lifetime, funding sufficiency, real anchor, artifact or bootstrap-trust selection follows.
No new Bank/build/private/sign/simulation/send/funds; prior local runtime is retained. Next finalize the concrete startup trust/version/funding/lifetime/resume package and Clock-before-votes binding.
Integration only, main 824342d/protected 3677fee, reserve 2 GiB; consumed scopes are not renewed. See [consolidated evidence](PIV1_TESTNET_CONSOLIDATED_STARTUP_BUDGET.json).

## Retained local startup composition

**Retained checkpoint — local deployment, governed initialization and heartbeat pass (2026-10-21 Europe/Warsaw).**
D-048 conditional permission is retained: **READINESS UNMET / NO LIVE TRIGGER / PUBLIC NOT READY**.
Final v5 passes 11 local entries/23 zero signature slots/115,000 local fees; root/separate audits verify 13 maps, 633 account records and 46 ordered CPIs (41 initializer).
Program/PD and all 16 PIV targets start absent; native deployment, four local Squads approvals, paused initialization and activity-only heartbeat succeed.
Measured initializer CU/loaded bytes are 992,404/3,833,006; same-H2 final is 104,027,480 and G0 final 1,008,434,960, including G0-only buffer refund 8,569,960.
Four host builds and three processes are preserved, including compiler and harness failures; the final complete pass does not erase them.
Buffer/recipient/external/ALT/Clock fixtures and unsigned Bank 4.2 limit this proof: no live control, upload, whole lifecycle or Testnet 4.4 replay; artifact/bootstrap trust/real anchor remain unselected.
Next consolidate the exact public startup/trust/version/resource/funding package and freeze the real Clock anchor before storage/votes. M4 OPEN_UNWAIVED/stopped drafts and consumed scopes remain untouched.
No new RPC/private/signing or LIVE funds/authority/deployment; 367 retained tracked inputs and 63 source pins matched before this documentation metadata change.
Integration only, main 824342d/protected 3677fee, reserve 2 GiB. See [local startup evidence](PIV1_TESTNET_STARTUP_GOVERNED_INITIALIZER.json).

## Retained offline existing-ALT initializer

**Retained checkpoint — offline initializer reuses an existing ALT (2026-10-21 Europe/Warsaw).**
D-048 conditional permission is retained: **READINESS UNMET / NO LIVE TRIGGER / PUBLIC NOT READY**.
Root v2 passes seven host groups and template/null commands (48 missing inputs); root/separate audits check 18 synthetic packets and 38 zero signature slots.
The supplied 568-byte ALT preserves full-u64 slots, exact 16 targets and strict later-context checks; no ALT setup or reuse-only authority signature is emitted.
V1 had six passing groups and one fixture failure before the planner call; only the fixture changed, then v2 passed. Both runs remain preserved.
Snapshots are unauthenticated/not refreshed; zero new ALT rent outflow is not a fee, refund or complete funding quote. Prior local runtime evidence is retained, not rerun.
Next assemble the exact governed initializer/trust/version/resource/funding package and freeze the real Clock anchor before storing/votes; artifact/bootstrap selection remains open.
No RPC/private/signing/funds/build/Bank or live action; M4 OPEN_UNWAIVED/stopped drafts and consumed scopes stay untouched.
Integration only, main 824342d/protected 3677fee, reserve 2 GiB. See [existing-ALT initializer evidence](PIV1_TESTNET_EXISTING_ALT_INITIALIZER.json).

## Retained bounded local bootstrap runtime

**Retained checkpoint — local atomic bootstrap and deployed heartbeat pass (2026-10-21 Europe/Warsaw).**
D-048 conditional permission is retained: **READINESS UNMET / NO LIVE TRIGGER / PUBLIC NOT READY**.
One guarded host build/run passes two local transactions, 1,035/601 bytes, seven zero signature slots and 35,000 local fees.
Native loader verifies the retained ELF at the actual PIV ID; fresh Program/PD show final vault 0 authority; slot 2 production heartbeat succeeds.
Root/separate audits verify four full maps, 159 account records and one native PD-create CPI at outer 7/stack 2; heartbeat changes only G0 fee/reward 0 activity.
Measured bootstrap/heartbeat CU are 5,940/59,920; loaded bytes 895,430/897,649. Buffer/app fixtures and unsigned entry limit this proof.
Local Bank 4.2 is not retained observed Testnet 4.4/full replay; no upload/initializer/full lifecycle, real signatures or Squads votes are proved.
Bootstrap trust/artifact selection and consolidated readiness remain open; prior direct Deploy CPI stays INVALID_DIRECT_DEPLOY_CPI_DO_NOT_EXECUTE.
Next prepare the exact governed initializer/trust/version/resource/funding package. M4 OPEN_UNWAIVED/stopped drafts and consumed scopes stay untouched.
No RPC/private reads/new keys/signing or LIVE funds/authority/deployment action; no PIV rebuild; 198 inputs unchanged.
Integration only, main 824342d/protected 3677fee, reserve 2 GiB.
See [bounded local runtime evidence](PIV1_TESTNET_ATOMIC_BOOTSTRAP_RUNTIME.json); no routine approval question or live trigger follows.

## Retained atomic bootstrap proposal

**Retained preparation — unselected atomic top-level bootstrap proposal (2026-10-21 Europe/Warsaw).**
D-048 conditional permission is retained: **READINESS UNMET / NO LIVE TRIGGER / PUBLIC NOT READY**.
One offline assembly and six host groups pass: four complete wires 510/1,232/968/1,035 bytes; the final has six zero signatures.
Proposed G0/G1/G2/G3 endorsements cover the exact message with H2/PIV, but are not Squads votes or on-chain membership/hash/threshold enforcement.
G0 remains Buffer writer until inclusion and temporary initial authority; atomic handover intends final vault0, with no selected bootstrap exception.
Retained rents/fees project H2 peak 4,546,036,120 and G0 fees 4,720,000; no fresh quote, runtime, signatures or complete funding proof.
The prior direct loader-CPI recipe remains INVALID_DIRECT_DEPLOY_CPI_DO_NOT_EXECUTE; this wire pass does not close ELF/runtime compatibility.
Next prepare separate positive validation and the exact package/trust controls; no automatic fallback, routine approval request or new live action.
Zero RPC/private/new-key/sign/funds/build/Bank here; 198 retained inputs match. M4 OPEN_UNWAIVED/stopped drafts and consumed scopes stay untouched.
Integration only; main 824342d/protected 3677fee, reserve 2 GiB. See [proposal](PIV1_TESTNET_ATOMIC_BOOTSTRAP_PROPOSAL.json).

## Retained artifact/loader blocker

**Retained checkpoint — D-048 conditional permission retained; loader recipe blocked (2026-10-20 UTC).**
Readiness is unmet: **NO LIVE TRIGGER / PUBLIC NOT READY**; no M4 waiver or scope renewal.
One guarded host build passed; the first local Bank run failed after seven successful setup/governance steps.
The atomic step rejects loader Deploy CPI before native loader execution: **INVALID_DIRECT_DEPLOY_CPI_DO_NOT_EXECUTE**.
Eight packets contain 15 zero signature slots; local feeDetails total 75,000. No ELF deployment/canary/upload/initializer proof.
Local Bank 4.2 and official 4.4 source share this CPI restriction; loader-branch-only review was insufficient.
Four Testnet read-only RPC/two HTTP plus four official source GET; no keys/signing/live funds or PIV build; 198 retained inputs match.
Next prepare a separately reviewed, unselected top-level bootstrap/handover alternative and exact remaining package; no automatic fallback.
M4 OPEN_UNWAIVED/stopped drafts untouched; D-041/D-043/D-045/D-047 consumed; integration only, main 824342d/protected 3677fee, reserve 2 GiB.
See [actual blocked result](PIV1_TESTNET_ARTIFACT_LOADER_READINESS.json); conditional D-048 does not make this invalid recipe executable.

## Retained unsigned recipient provisioning proposal

**Retained continuation — unsigned recipient provisioning proposal (2026-10-20 UTC).**
One atomic legacy 360-byte/two-zero-signature proposal transfers 650,240 each from
H2 to accepted HTFP/Team vaults 1/2; G0 fee quote/proposed cap 10,000 is separate.
Both recipients remain absent at 454849119; no funding occurred. H2/G0 were refreshed,
source and ALT state were not. Final height 406365015 exceeds 406364757: ARCHIVED
EXPIRED—DO NOT SIGN OR SEND. Nine read-only RPC/five HTTP and separate reviews pass.
D-039 preparation/D-046 purposes only; D-047 consumed, no new live authorization.
No private/key/sign/simulation/send/funds/application tests; 198 retained inputs unchanged.
M4 open/unwaived/stopped drafts untouched; M5/public NOT READY/PIV NOT AUTHORIZED.
Next prepare artifact compatibility/exact governed package; later live actions need scope.
Integration a9944ed/main 824342d/protected 3677fee; preserve 2 GiB and immutable prior records.

See [proposal](PIV1_TESTNET_RECIPIENT_PROVISIONING_PLAN.json) and [guide](PIV1_TESTNET_RECIPIENT_PROVISIONING_PLAN.md).

## Retained D-047 finalized funding and ALT setup

**Retained continuation — D-047 funding and ALT finalized, scope consumed (2026-10-20 UTC).**
Root finalized exactly one 4.7-SOL source→H2 credit, one ALT create and exact 16
extension at 454845162/454845438/454845694; fees 5,000/10,000/10,000, total 25,000.
Actual ALT 4SoVCaX8tzTE1R6jGMJTArPq75afvBtVyr93Mm6hbTFF holds 3,535,680;
final 454845700 verifies owner/authority G0/active/all 16 and strict later-slot warmup.
Final H2/source/G0 are 4,696,464,320/128,763,968,087/999,980,000 lamports.
These are factual balances, not future spending authority. D-047 is consumed: no repeat.
Root and separate phase/aggregate reviews verify five signatures/full deltas.
92 RPC/90 HTTP comprise 86 ordinary reads, three signed simulations and three sends.
No retry/new keys/program-key read/recipient/PIV/authority action beyond authorized ALT.
Canonical Rent/image and exact actual debits pass; no inclusion-time atomic rent cap.
Old tests/Bank/SBF and D-046 expired archives are retained, not rerun or rewritten.
M4 open/unwaived/stopped drafts untouched; M5/public NOT READY/PIV NOT AUTHORIZED.
Next prepare remaining package under existing mandate; later sensitive live actions need exact scope.
Integration baseline 3b3ee0f; main 824342d/protected 3677fee unchanged; preserve 2 GiB.

See [actual result](PIV1_TESTNET_FUNDING_ALT_SETUP.json) and [guide](PIV1_TESTNET_FUNDING_ALT_SETUP.md).

## Retained D-046 profile and unsigned funding/ALT packets

**Retained continuation — D-046 profile and exact unsigned funding/ALT packets (2026-10-20 Europe/Warsaw).**
Clean takeover is integration `77968ce` as jerem/WeatherTrader2; main `824342d`,
protected Task 2.3 `3677fee`. The founder accepts the proposed profile and requests
exact funding/ALT packet preparation only. Accepted roles/slots/permutation, vaults
0/1/2 and recipient purposes, pause=true and 1x capacity policy now populate the
package. Actual anchor/artifact/funding/live ALT/transport remain unset.
Root derives a new candidate from actual finalized SlotHashes, then prepares three
complete unsigned packets: source→H2 4.7 SOL, ALT create and exact 16 extension.
Full sizes 215/346/858 count 1/2/2 zero signatures; observed fees 5,000/10,000/10,000.
Candidate 4wDohUABtup3qve9qxXYHEqif3QcbjKKpUqZWsKeWMcS was absent at 454837433.
R56/R568=934,720/3,535,680; H2 projected 4,696,464,320 requires actual prior funding,
not simulated state. Source/G0/H2 observations prove no private-key control or send.
Final freshness proves blockhash expired and ALT recent slot left SlotHashes.
All three wires are ARCHIVED EXPIRED—DO NOT SIGN OR SEND; 11 read-only RPCs/five HTTP
batches and separate actual-wire/freshness reviews are bound without rebinding.
No recipient packet, keys/private reads, signing, simulation, send, funds, ALT or
authority operation, build/application tests/Bank/SBF. Old runtime evidence is retained;
current pool/referrer/Squads facts and artifact selection are not refreshed.
D-046 is profile acceptance/preparation only; D-041/D-043/D-045 remain consumed.
M4 open/unwaived, stopped drafts untouched; M5/public NOT READY/deploy NOT AUTHORIZED.
Next requires exact future scope plus fresh state/lifetimes before any signing/send.
Root owns reviewed integration publication; preserve evidence and the 2-GiB reserve.

See [packet guide](PIV1_TESTNET_FUNDING_ALT_PACKETS.md) and [complete public unsigned packets](PIV1_TESTNET_FUNDING_ALT_PACKETS.json).

## Retained consolidated authorization card proposal

**Retained continuation — consolidated authorization card proposal (2026-10-20 Europe/Warsaw).**
Clean takeover is integration `6818e62` as jerem/WeatherTrader2; main `824342d`,
protected Task 2.3 `3677fee`. A non-executable card consolidates proposed vaults
0/1/2, G0..G5 slots/permutation [3,1,4,0,5,2], G0 roles and exact ALT16 contents.
It recommends initial pause=true and technical loader1x, without selecting either
or the artifact. KIF anchor remains null: propose a fresh official Clock literal
before initializer storage, then exact signed/voted bytes, fixed 30-day periods; pause does not stop Clock/KIF.
A proposed future one 4WK→H2 credit is 4,700,000,000 lamports, source fee cap 10,000;
no G0 refill. Conditional H2 model is 4,611,938,960, counting one required initializer residual,
with 88,061,040 unallocated headroom, not spending authority. G0 fees are separate.
Actual live ALT/recent slot, fees, funding packets and total wallet sufficiency remain
unproved. Funding/ALT/two-recipient scope would require future explicit authorization;
it would not authorize buffer upload/handover, deployment, initializer or economics.
Existing selected package inputs remain unchanged; role/purpose acceptance is false.
This documentation task has zero RPC/private reads/keys/signing/simulation/submission/
funds/authority/build/tests. Prior 3/40 RPC records and runtime evidence are retained,
not refreshed. No signer/helper/runtime readiness is claimed or new decision made.
D-039 preparation; D-041/D-043/D-045 consumed. M4 open/unwaived, stopped drafts
untouched; M5/public NOT READY, deployment NOT AUTHORIZED. Next resolve explicit
profile/purpose acceptance and separately scoped fresh ALT/funding/provisioning review.
Root owns reviewed integration publication; preserve evidence and the 2-GiB reserve.

See [card](PIV1_TESTNET_AUTHORIZATION_CARD.md) and [public summary](PIV1_TESTNET_AUTHORIZATION_CARD.json).

## Retained proposed governed loader recipe

**Retained continuation — proposed governed loader recipe (2026-10-20 Europe/Warsaw).**
Clean takeover is integration `1628ff0` as jerem/WeatherTrader2; main `824342d`,
protected Task 2.3 `3677fee`. A concrete unapproved loader-v3 recipe derives a
G0 seeded Buffer without a new key, atomic create/initialize, and 936 bounded
uploads. Proposed buffer-only handover to Squads vault0 precedes fresh full-byte
verification and votes; no hot PROGRAM authority or onchain hash guard is claimed.
Final Program creation and Squads deployment are atomic: 815 bytes, G0/H2/existing
PIV program outer signatures, vault CPI signature only. Separate review checks
956/957-byte upload boundary, direct compact318 and 945 packets/953 zero slots.
Conditional 1x/2x H2 peaks are 4,552,746,800/9,097,070,960 lamports; Buffer returns
to the same H2 before ProgramData funding. Optional H2 reserve is a budget choice,
not a loader rule. G0 fee projection is 4,765,000, with no fresh recipe fee quote.
Other prices are retained; root's three new read-only RPCs check genesis, named
feature accounts and rent419. The named old-SBPF disable account is absent, not
full runtime/deployability proof. No wallet refresh, keys/private reads, signing,
simulation, sends, funds, authority operation, artifact execution or new build/runtime.
Existing selected inputs remain unchanged; recipe/capacity/artifact choices are unaccepted.
D-039 preparation continues; D-041/D-043/D-045 stay consumed. M4 open/unwaived,
stopped drafts untouched; M5/public NOT READY, deployment NOT AUTHORIZED.
Root owns reviewed integration publication; preserve evidence and 2-GiB reserve.
The single M5 register owns readiness; exact future handover/funding/deployment need scope.
Next consolidate remaining recipient/ALT/funding/startup inputs into one exact founder approval card.

See [recipe](PIV1_TESTNET_GOVERNED_LOADER_PROPOSAL.md) and [public summary](PIV1_TESTNET_GOVERNED_LOADER_PROPOSAL.json).

## Retained proposed governance, ALT and budget

**Retained continuation — proposed governance, ALT and budget (2026-10-20 Europe/Warsaw).**
Clean takeover is integration `76cbe9d` as jerem/WeatherTrader2; main `824342d`,
protected Task 2.3 `3677fee`. The public governance/ALT/budget proposal is concrete
and unapproved: vault indices 0/1/2, PIV slots G0..G5, permutation [3,1,4,0,5,2],
six revision-0 reward PDAs, G0 creator/executor/fee payer/ALT authority, G0..G3
approvers and distinct H2 rent payer. Actual selected package fields remain null.
Root made 40 read-only official Testnet RPC requests in seven HTTP batches, and ran
one offline sizing run. Separate review checks 12 unsigned packets/22 zero slots,
ALT16 and the conditional rent cashflows. Eleven contextual fee quotes sum to
100,000 lamports; execute fee is null after the missing-ALT rejection, so no full
fee budget or cap is established. Conditional H2 envelopes are 51,887,120 shared34
or 52,222,400 distinct35 rent-only lamports, before fees/operations/deployment.
G0 alone receives the buffer refund; it never reduces H2 funding. H2 is absent/zero.
Loader allocation components and operational advances are conditional, not a real
peak budget. ALT/live indices, startup pause, KIF anchor, funding, test capital and
artifact deployment selection remain open. No keys/private reads, signing, simulation,
sends, funds, deployment or authority changes; old tests/Bank/SBF are retained.
D-041/D-043/D-045 remain consumed; the source's additional 10 SOL has unknown provenance.
M4 remains open/unwaived, stopped drafts untouched; M5 preparation/public NOT READY,
deployment NOT AUTHORIZED. Root publishes reviewed integration only; preserve the
public proposal/evidence and 2-GiB reserve. The single M5 register owns readiness.

See [proposal](PIV1_TESTNET_GOVERNANCE_ALT_BUDGET_PROPOSAL.md) and [public summary](PIV1_TESTNET_GOVERNANCE_ALT_BUDGET_PROPOSAL.json).

## Retained offline deterministic PIV address map

**Retained continuation — offline PIV address map (2026-10-20 Europe/Warsaw).**
Clean takeover is integration `7c8d926` as jerem/WeatherTrader2; main `824342d`,
protected Task 2.3 `3677fee`. The [public address map](PIV1_TESTNET_PROGRAM_ADDRESS_MAP.json)
binds the actual D-045 program ID to 12 deterministic addresses: ten fixed genesis
targets, virtual PivAuthority and loader-v3 ProgramData. Exact seeds, canonical
bumps, derivation domains, target indices and source-expected owners/sizes are public.
PivAuthority is not an allocated genesis account; ProgramData total size/rent is unknown.
Six reward addresses remain null: PIV guardian slots are unselected. Genesis revision
0 is a source constant only, not an observed current revision or a new economic choice.

Root executes one public offline helper with 22 pinned inputs. Separate independent
SHA-256/Base58/Edwards arithmetic confirms all 12 addresses and canonical bumps.
This is host derivation evidence, not account existence/absence/virginity, balances,
prefunds, actual ownership, current authority, rent, resource or runtime proof.
No private inspection, new keys, RPC, signing, transactions, funds or deployment occurs.
Old tests/Bank/SBF, artifact binding and chain observations are retained, not refreshed.
Only this deterministic mapping gap closes. ALT, funded recipients/vault indices,
PIV slots, pause/KIF anchor, funding/fees and artifact deployment selection stay open.
D-041/D-043/D-045 remain consumed; H2 was last observed empty. M4 open/unwaived,
stopped drafts untouched; M5 preparation/public NOT READY/PIV deployment NOT AUTHORIZED.
The single M5 register owns readiness. Root publishes reviewed integration only;
preserve receipts and the 2-GiB reserve. Git and
`/tmp/piv1-m5-program-address-map-20261020-a/publication.json` record identity.

## Retained Testnet program identity generation — D-045 consumed

**Retained continuation — Testnet program identity generated once (2026-10-20 Europe/Warsaw).**
Clean takeover is integration `9f3459a` as jerem/WeatherTrader2; main `824342d`,
protected Task 2.3 `3677fee`. Founder **“je confirme et j'autorise”** authorizes
D-045's exact one-key scope. Actual disposable Testnet program public identity:
`GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux`.
[Public setup](PIV1_TESTNET_PROGRAM_IDENTITY_SETUP.json) records completed D-045,
now consumed: no regeneration, retry or further sensitive action is authorized.

Helper v2 `7f041107db97952d31819aa6027fd4f90f5846464455838518e242508a6be14d`
passes separate source review; root executes once and independent public-result
review passes. New outside-Git directory0700/file0600 belongs to jerem, fsynced;
one new-descriptor read validates64-byte JSON/public derivation without signing.
Existing private-key reads0; RPC/signatures/transactions/funds/fees/deployment/
Mainnet/authority transfer0. No private bytes/file hashes are published. Storage
is unencrypted, not independent custody; snapshot/zeroization are not assured.
Account existence/balance/loader proof stays null/unknown, without fresh RPC.

This is new host key-generation evidence only. All198 retained inputs stay intact;
old tests/Bank/SBF, artifact/source binding and D-041/D-043 chain evidence are not
rerun/refreshed. Setup/evidence retain pre-execution metadata/resolver/Path.open
corrections; none is a failed generation/application run. Proposal files stay immutable.
Only public ID is selected; artifact deployment selection, funded fee/rent package,
ALT authority/table, slots/vault indices/recipients, pause/KIF anchor/test amounts
remain open. D-041/D-043 consumed; H2 last observed empty. M4 open/unwaived/stopped
drafts untouched; M5 preparation/public NOT READY/PIV deployment NOT AUTHORIZED.
Root publishes reviewed integration only; preserve receipts and 2-GiB reserve.
Git and `/tmp/piv1-testnet-program-identity-execution-20261020-a/publication.json` record identity.

**Retained preparation — dedicated PIV program identity proposal (2026-10-20 Europe/Warsaw).**
Historical pre-D-045 scope; only the completed one-key authorization/result above supersedes it.
Clean takeover is integration `a42aed6` as jerem/WeatherTrader2; main stays
`824342d`, protected Task 2.3 `3677fee`. One configured Sol/High documentation
writer and separate Sol/Extra High review prepare the exact generation-only
[program identity proposal](PIV1_TESTNET_PROGRAM_IDENTITY_PLAN.md).
The proposal is NOT AUTHORIZED: one disposable Testnet Ed25519 program key,
zero guardians/payers/ALT keys, zero RPC/signing/transactions/funds/fees/deployment.
D-041 explicitly excluded the PIV program key; D-041/D-043 are consumed. A routine
continuation does not authorize this sensitive action. All existing private keys,
including the original funding source, remain outside the proposed scope.

Root freshly matches candidate894,552-byte ELF/e29735e1, its header, all132
production/host source files against HEAD/worktree/retained binding, retained build
receipt/log hashes and198 other retained inputs. Native runtime-ID wiring supports
later identity binding without a static-ID source edit; no real-address deployability,
new build/reproduction/runtime, application test or chain observation is claimed.
Existing tests/Bank/SBF and D-043 evidence remain retained, not rerun/refreshed.

The future key would use a new outside-Git0700 directory/0600 exclusive file owned
by jerem, no symlinks/overwrite/regeneration/backups/global wallet changes. Existing
paths or partial failure require STOP. Only public-key/completion metadata may be
published; no private content/hash/log/chat/Git exposure. Ordinary local JSON is
unencrypted, not independent custody; provider snapshots/zeroization are not assured.
No private directory/file/key is created or inspected by this preparation.

Next obtain explicit approval for that one-key generation scope, then bind the
actual public identity during authorized preparation; future funding/signing/PIV
deployment/authority transfer remain separately gated. No guardian slots, vault
indices, recipients, initial pause, KIF anchor or test amounts are silently chosen.
M4 open/unwaived/stopped drafts untouched; M5 preparation/public NOT READY/PIV
deployment NOT AUTHORIZED. Root publishes reviewed integration only; Git and
`/tmp/piv1-m5-program-identity-preparation-20261020-a/publication.json` record identity.
Preserve all proposal drafts, source/artifact receipts and the 2-GiB reserve.

## Retained offline one-seat guardian synchronization

**Retained continuation — offline one-seat guardian synchronization (2026-10-20 Europe/Warsaw).**
Clean takeover is integration `32aae62` as jerem/WeatherTrader2; main stays
`824342d`, protected Task 2.3 `3677fee`. One configured Sol/High writer and separate
Sol/Extra High review add a public-manifest PIV synchronization planner, seven Node
groups, nullable example and append-only CLI usage. Production/economics, old
executable clients, dependencies, toolchains and ELFs are unchanged.

Root's first suite passes 7/7 plus template/null CLI; the null example has 38
missing unconditional inputs and plan null. Three actual synthetic CLI reports
retain 25 full unsigned legacy packets (direct7, buffered9/9). Independent cursors
bind PIV1UG01/51 bytes/24 roles, compact853/create868, old/current/new set distinction,
full-u64 revision+1/slot PDAs and the external native rent payer's execute signature.
Direct create1195 fits; 1291/1387 use canonical buffer first chunks761/665, both1232
bytes, remaining92/188 and finish477/573. Execute997/1093/1189 fits for1/2/3 signers.
All packets carry three explicit resource requests; no ALT/top-level vault signature.
Buffer closure refunds creator, not automatically the parent rent payer.

This is only PIV synchronization AFTER a separately approved/executed external
Squads member change. The current NEW set approves this exact one-seat action;
old PIV slots/revision authenticate old rewards. It proves neither old-set votes,
historical same-multisig continuity nor actual membership change. External Squads
rotation composition remains unimplemented. Six next-revision reward PDAs need
current rent/prefund checks and an external signing payer retaining its rent floor.
Old earned records/liabilities and frozen distributions persist; unchanged identities
retain prior activity. No actual current state/control/votes/funding/fees/resources,
new account allocation, on-chain synchronization or live eligibility is established.

Only new host/CLI results are claimed; old tests/Bank/SBF and D-041/D-043 chain
observations are retained, not rerun/refreshed. Pre-execution arithmetic, test-fixture
and root-parser syntax corrections are preserved; no product defect/failed app run.
All 198 other retained inputs and prior CLI README59,945-byte prefix persist.
M4 open/unwaived/stopped drafts untouched; M5 preparation/public NOT READY/PIV
deployment NOT AUTHORIZED. D-043 consumed/H2 empty. No RPC, keys/signing, submission,
fund movement, authority transfer, deployment or Mainnet action occurs here.
Next assemble the exact funded PIV identity/artifact/ALT/recipient/founder package;
external member-change preparation stays a separate open scope. No actual guardian,
slot/vault index, pause or KIF anchor is selected. Root publishes reviewed integration
only; Git and `/tmp/piv1-m5-guardian-sync-plan-20261020-a/publication.json` record identity.
Preserve all attempts, public reports, reviews and the 2-GiB reserve.

## Retained offline governed recipient replacement

**Retained continuation — offline governed recipient replacement (2026-10-20 Europe/Warsaw).**
Clean takeover as jerem/WeatherTrader2 is `824342d`; main stays there and protected
Task 2.3 stays `3677fee`. One configured Sol/High writer and separate Sol/Extra High
review add one offline public-manifest planner, seven Node groups, nullable example
and append-only usage. Production/economics, existing executable clients,
dependencies, toolchains and ELFs are unchanged.

Root's first suite passes 7/7; standalone template/null commands pass, with 33
missing fields and plan null in the example. Three actual synthetic CLI reports
(shared/middle/distinct actors) retain 21 complete unsigned legacy packets.
Independent source/PDA/byte cursors bind native PIV1UR01/12 bytes/18 roles,
616-byte compact and 631-byte create data. Full create958/1054/1150,
proposal343/439/535, approval301/397, execute831/927 count every signature slot.
No ALT/buffer/top-level vault signature is needed. Explicit recipient indices and
addresses bind distinct current-multisig vault PDAs; PIV guardian slot order and
full-u64 revision/indices remain exact. Runtime funding/System ownership/current
authority/four actual votes/Clock/timelock/resources/eligibility are not proved.
Native update writes only current Config recipients; active rounds keep frozen
recipients. No native economic/rent movement; parent Squads creation needs external
rent. Supported recipients are funded empty System vault PDAs, not general
program-owned destinations or proof of exclusive 4/6 spending control.

These are new host/CLI executions only. Old tests/Bank/SBF and D-041/D-043 chain
observations are retained, not rerun/refreshed. The pre-execution test-fixture
context correction is preserved in v1/v2; it is no product defect or failed test run.
All 198 other retained inputs and the 55,442-byte prior CLI README prefix persist.
M4 open/unwaived/stopped drafts untouched; M5 preparation/public NOT READY/PIV
deployment NOT AUTHORIZED. D-043 consumed/H2 empty; no RPC, keys/signing, submission,
funds, authority transfer, deployment or Mainnet action occurs in this task.
Next finish remaining guardian-change/synchronization composition and exact PIV
identity/ALT/recipient/funding/founder package; no slot/index/pause/KIF-anchor choice
is inferred. Root publishes reviewed integration only; Git and
`/tmp/piv1-m5-recipient-plan-20261020-a/publication.json` record identity.
Preserve all frozen drafts, public CLI reports, reviews and the 2-GiB reserve.

**Retained publication — D-044 founder-authorized main integration (2026-10-19 UTC).**
The founder explicitly requests publishing all validated work to GitHub main.
This covers the nine reviewed commits after `e8f33f311f427c02529108fdd39fb85691f99479`
through `df1f911f5a10a15fd573cab8e1d317f3ee6b2b8e`, plus this separately reviewed
documentation checkpoint, by normal fast-forward publication. Earlier main and
integration-only statements below retain their historical scope. Git and
`/tmp/piv1-main-publication-20261019-b/publication.json` record the actual resulting
main/integration identity. Protected Task 2.3 stays `3677fee`.
Only authorization/checkpoint documentation changes in this publication turn;
prior implementations, test results and D-041/D-043 chain observations are retained,
not rerun or refreshed. M4 remains technically incomplete with its criterion
open/unwaived and stopped drafts untouched. M5 preparation continues; public package
NOT READY and PIV deployment NOT AUTHORIZED. Consumed D-043 is not renewed.
No new economic decision, founder delivery acceptance, keys/signing, funds,
authority transfer, deployment, release/tag or history rewrite is authorized.
Next complete the exact PIV identity/ALT/recipient/funding and remaining governed
operator package. Subsequent work returns to reviewed integration publication
unless separately authorized for main. Preserve evidence and the 2-GiB reserve.

## Retained offline governed pause/release operator

Baseline `92d9d0f` is clean integration as jerem/WeatherTrader2; main `e8f33f3`,
protected Task 2.3 `3677fee`. The missing founder emergency pause/release composition
is now prepared through the real production instruction boundary. This is a bounded
client implementation, not a validation-only detour or new economic/governance rule.

The [planner](../clients/cli/pause-plan.cjs), [tests](../clients/cli/pause-plan.test.cjs),
[null manifest](../clients/cli/pause-plan.example.json) and appended
[usage](../clients/cli/README.md) consume only explicit public declarations.
`action:set-pause` and boolean `paused` encode exact 11 bytes
`PIV1PS01 | 1 | vaultIndex | bool`. False releases; neither branch is a toggle.
The sixteen native roles are Program, ProgramData, multisig, proposal, transaction,
vault, Instructions, Config, registry, six CURRENT revision/guardian/SLOT reward PDAs,
Clock. Config alone is native writable; the vault is native readonly signer via
Squads CPI. PIV slot order is preserved, never sorted to match Squads member order.

Exactly seven full packets compose direct `vault_transaction_create`, already-Active
`proposal_create(isDraft=false)`, four distinct approver packets and direct
`vault_transaction_execute`. Compact is **549 bytes**, header [1,0,1,16], exact
single 11-byte child instruction/no lookup/no ephemeral signer; creation data is
**564 bytes**. The Program self-role shares its stored program key. Stored/native
multisig/proposal/transaction remain readonly; only the outer proposal is globally
promoted writable. The PDA vault never requires a top-level signature.

| Packet | Full legacy bytes for distinct signature unions |
|---|---|
| Create, one/two/three signers | 891 / 987 / 1,083 |
| Proposal, one/two/three signers | 343 / 439 / 535 |
| Each approval, one/two signers | 301 / 397 |
| Execute, one/two signers | 765 / 861 |

Every zero signature slot is counted; all fit 1,232 bytes, without ALT/buffer or
truncation. Each packet carries three explicit requested CU/heap/loaded-byte limits;
no priority fee. These are encoding declarations, not measured sufficiency. Outer
creator, executor and approvers must be declared current members; only selected
direct signer roles require on-curve keys. Fee/rent payer overlap is supported;
known reserved/derived aliases reject even when unrelated required fields are
missing. All full-width indices/revision strings preserve exact u64 seeds. Next
index is declared current+1 before creation; later unrelated creations may advance
the current index without staling this action. Runtime requires this index above
actual stale and not above actual current, exact current authority/member/permissions,
Approved status with four valid votes and released Clock/timelock. No timestamp,
period/activity, initial pause, PIV ID/slot/vault choice or actual approval is chosen.

Root's **first actual Node suite passes 7/7**, no skips/failures/stderr. Source checks
bind 32 unchanged repository/SDK files and six retained source/IDL interface references
under Squads revision64af733. The external paths are references, not runtime archive
dependencies or deployed-source equality. Existing initializer test fixture import
has a registration guard; its older eleven-test suite is not rerun. New finite
generated coverage includes 42 boundary revision/index pairs plus 32 generated
slot/u64/boolean/vault cases, literal independent native/compact/Squads argument
and full legacy cursors, all signer unions/global privileges, explicit false/true,
partial/alias/range/duplicate/unknown cases and all null fields.

Six **actual synthetic CLI** manifest/report pairs are retained in
`/tmp/piv1-pause-public-test-wcASDZ`: pause/release × shared/middle/distinct. Root
and the separate reviewer independently audit all **42 complete packets**, every
static key/privilege, zero signature, canonical PDA/slot/u64 binding, fixed native
roles, resource payloads and each governance argument. Root's standalone template
and null-example commands also pass; the latter reports **30 missing fields** and
`INCOMPLETE/plan:null`. Complete input yields only `OFFLINE_PLAN_ONLY`, all live
readiness/authorization checks false, previous pause/event/eligibility unknown.

A draft known-partial native-role alias was moved before the incomplete return
and covered by a regression before the first Node execution; native-vs-parent rent
wording was clarified before tests. Root's initial guard included the authorized
README append among byte-identical retained inputs and stopped before Node; the
correct scope is **198 unchanged complete inputs plus exact 49,050-byte README
prefix**. Root's audit helper also had a syntax-only draft correction before its
first successful parser execution. Original drafts/stops/receipts are retained;
none is a failed application test/runtime or a production defect. Root's erroneous
mental +100-byte execute sum was likewise corrected against the independent
source arithmetic before testing. No oracle was changed to fit a failed run.

**Limits:** no RPC, key access/generation, signing/submission, fund movement,
PIV deployment, authority transfer or Mainnet operation. No new Rust/Bank/SBF
build or prior runtime/full-suite run. Native PIV pause edits only Config.paused,
without economic/rent transfer or cadence/HWM/frozen-round changes; upstream
Squads account creation requires external rent and network fees, still unknown.
The actual D-043 multisig/return below remains retained chain evidence, not freshly
observed; one-shot scope consumed and H2 zero. This tool neither funds nor selects
that payer. It proves no current account validity, four real votes, transport,
actual rent/funding/resources, timelock release or live outcome.

Next complete exact PIV identity/artifact/ALT/recipient/funding and remaining
operator package. Offline pause/release encoding closes this composition gap;
public signing/submission, recipient update and guardian sync/rotation compositions
remain open. Initial pause/slots/vault indices/KIF anchor stay unselected. M4
criterion open/unwaived and stopped operation/drafts untouched; M5 preparation,
public NOT READY, deployment NOT AUTHORIZED. Root publishes reviewed integration
only. Evidence `/tmp/piv1-m5-pause-plan-20261019-a`; preserve all synthetic reports,
original attempts and 2-GiB reserve. Git/publication receipt records completion.

## Retained finalized Testnet Squads setup and atomic return — D-043

The founder's **“go j'autorise faut qu'on avance”** approves the exact revised
atomic return-plus-creation under [D-043](PIV1_DECISIONS.md), superseding only the
old single-instruction/gross-debit gate. Root ran the separately reviewed executor
once as jerem/WeatherTrader2 from clean integration `be4b387`; main stays
`e8f33f3`, protected Task 2.3 `3677fee`. No implementation/dependency/artifact change.

**ACTUALLY FINALIZED / ONE-SHOT AUTHORIZATION CONSUMED.** The
[public setup record](PIV1_TESTNET_SQUADS_SETUP.json) contains exact committed
transaction/account bytes and evidence bindings. Signature:
`51BqDxFxy9E8aejSiXEN8miwFr7Nqvs7S32UbzNu2cF9ivbvjWsFEKTnoVhTjP6aXVhekh6z1CbK1VVySLEnwwSn`.
Slot **454165126**, finalized account reread **454165136**; multisig
`9mwto7RNokYc8n8MPtzHpubwwnKcborY2r9RnfZAScVS`, canonical bump 255.
Actual 330-byte account (298 logical plus 32 zero tail) exactly matches
`13c303dd102029bb90ec0f13c7938ee3d3eec7f7ebcb33a8558d11249359807e`:
six raw-key-sorted members, each permissions 7; threshold 4; config authority zero/
autonomous; timelock 0; rentCollector None; transaction/stale indices 0. This is
committed external Squads state, not merely unsigned simulation or PIV initialization.

| Observed item | Lamports |
|---|---:|
| Payer gross debit, including return | 1,000,000,000 |
| Original 4WK source credit | 997,663,360 |
| Multisig held rent | 2,326,640 |
| Two-signature network fee | 10,000 |
| Net own cost excluding returned funds | 2,336,640 |
| Net cost ceiling | 3,000,000 |
| Final H2 payer | 0 (RPC account purged/null) |
| Original 4WK source before / after | 122,466,309,727 / 123,463,973,087 |
| Each of six guardians, before / after | 1,000,000,000 / 1,000,000,000 |

One bounded Sol/High source writer and separate Sol/Extra High critical source
review freeze the new executor SHA
`d633b732854966bc7f20e3599da880bfa17f465d1acd391c482aaf3fa9f60401`.
Root binds only its approval hash after PASS, privately reads the two prescribed
existing Testnet keys, and independently verifies both actual Ed25519 signatures
with SDK and native crypto. No new key, original-source signature/debit, guardian
funding/debit or private material in Git/logs/chat. Fresh official genesis/image/
Config-zero-fee/rent/fee/absence/balance gates pass. Just-in-time refresh changes
only unsigned packet bytes 389:421; the two signature slots are then filled. The
rest of the compiled message,
refund recipient/value, exact 219-byte child payload and six ordered native roles
remain fixed. Signed simulation uses `sigVerify:true`, passes full state and
balances at **454165121**,
CU **19,134**. Zero payer is an empty System placeholder in simulation, null after
commit; only this exact final zero payer is normalized.

Root records an exclusive/fsynced intent and calls sendTransaction once with
maxRetries 0. Two status polls confirm finalization; response/signature/full
668-byte legacy packet match exactly. Root's independent complete 539-byte message
cursor checks eight global key privileges, actual 12-byte System refund first,
unchanged 219-byte Squads creation second, both signatures and all eight meta
pre/post balances. All-message lamport conservation leaves precisely the 10,000 fee.
One actual inner System createAccount under outer instruction 1 allocates 330 bytes/
2,326,640 rent; no treasury transfer or token/PIV call. Full Borsh decoding verifies
every field/member/tail against the accepted profile. Fourteen-account before/
presend/after maps preserve all six guardians, Config, program/ProgramData image,
System and absent treasury; only payer, source and created multisig differ.
Separate actual-evidence review independently checks the raw signatures/wire/state.

**15 new RPC requests**: 14 read-only requests (including one successful signed
simulation), one send. Signed simulation and committed execution each use 19,134 CU.
Root's public-only Python cursor and native-crypto signature audit pass on first
execution; syntax-only source checks are not a new application suite. No new
Rust/Bank/SBF build or old host-suite/runtime rerun. All 199 pinned production/
client/dependency/toolchain/artifact inputs remain unchanged; prior evidence is retained.
The previous 619-byte helper and separate-refund/unsigned atomic drafts stay
preserved and disabled; old approvals/pending statements below retain historical scope.

This closes **actual multisig creation** and this exact signed public transport,
not four-approval proposal execution, independent guardian custody, PIV slots,
actual ALT/recipient control, PIV deployment or complete public lifecycle. Six
local keys remain one-VPS custody. The empty H2 payer cannot fund later PIV work;
no refill or standing authority over original source/guardian funds follows.
Fresh future balances remain required. Net cost basis concerns originally funded
exposure, not an immutable gross-fee argument under unsolicited extra credits.

Next prepare remaining exact PIV identity/ALT/recipient/governed compositions and
funded founder package; retain open slot/vault-index/pause/KIF-anchor decisions.
No new live operation is authorized. M4 criterion stays open/unwaived; rejected
operation/drafts untouched; M5 preparation/public NOT READY/PIV deployment NOT
AUTHORIZED. Preserve all evidence in
`/tmp/piv1-squads-atomic-execution-20261019-a` and the 2-GiB reserve. Reviewed
integration only; Git and its publication receipt record completion identity.

## Retained creation hold and additional-refund proposal — D-042

The founder's direct **“oui j'autorise”** approves the exact one-instruction
creation/profile and **3,000,000-lamport total payer debit ceiling** from the prior
card; [D-042](PIV1_DECISIONS.md) records it. This is creation authorization,
not a deployment or acceptance decision. The original public proposal is preserved
byte-for-byte (SHA `6ceb6b796464e53036708bda12e22de9529d8b6459c3c8efec0c9b0649b00bff`);
its pre-approval flags are historical, superseded only for this exact scope.
Clean takeover was integration `ca9bc19`, main `e8f33f3`, protected Task 2.3
`3677fee`, jerem/WeatherTrader2, one worktree, about 20 GB free.

Root makes three fresh official read-only requests: expected genesis, twelve
finalized accounts at **454158959**, and rent330. Candidate multisig remains absent;
all seven wallets have 1 SOL. Config/image hashes match the approved input, creation
fee is 0 and rent is 2,326,640. One Sol/High writer prepares an unexecuted one-shot
creation helper; separate Sol/Extra High review finds no other source defect but
issues HOLD: `multisig_create_v2` reads mutable `ProgramConfig.multisig_creation_fee`
at inclusion and has no maximum-fee argument. Its fresh zero-fee/preflight/simulation
checks and post-debit assertions do not atomically enforce the ceiling with a
1-SOL payer. No signing, send or extra transfer followed. Preserved helper SHA
`f58eb0961de98dc24b5d85364469f0978c2fc67a66ae85a2812fc040f48fca24` stays unexecuted;
its authorization approval hash remains null. This is not a new PIV defect,
M4 runtime failure or platform rejection.

The [additional-refund proposal](PIV1_TESTNET_SQUADS_CAPPED_PAYER_PROPOSAL.json)
is a concrete **NOT AUTHORIZED / NOT EXECUTED** scope extension: one **atomic**
transaction prepends a System return transfer from existing payer H2 to original
funding source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna` before the unchanged
Squads creation instruction. The original source receives funds and never signs.

| Item | Lamports |
|---|---:|
| Current payer | 1,000,000,000 |
| Two-signature network fee | 10,000 |
| Return to original source, instruction 0 | 997,663,360 |
| Payer remaining for creation after fee and return | 2,326,640 |
| Squads creation rent / creation fee, instruction 1 | 2,326,640 / 0 |
| Expected payer after successful transaction | 0 |
| Gross payer debit including returned funds | 1,000,000,000 |
| Anticipated own net cost excluding returned funds | 2,336,640 |

The payer is emptied: gross debit **1 SOL**, of which **0.99766336 SOL** returns
to its original funding source. Net own cost is **0.00233664 SOL**, within the original
0.003-SOL budget. All six guardians stay 1 SOL. Both instructions succeed together
or their state changes roll back; failed inclusion can still charge the network
fee. No separate refund fee or non-atomic intermediate phase. Successful creation
empties the payer; finalized RPC may return null, while simulation returns an empty
zero-System placeholder. The preserved old creation executor must not run unchanged:
ordinary technical adaptation and separate final review must bind the new envelope,
source return and correct zero-payer representation before any later execution.

Root's one-use public preparer emits the **668-byte legacy** envelope: two zero
signature slots, eight static keys, header [2,1,3], exact 12-byte System transfer
then byte-identical 219-byte Squads payload and six native roles. Compared with
the approved 619-byte packet, only the new return instruction/account and resulting
compiled-message indexes are additional; the multisig profile/signers stay exact.
An independent root cursor decodes every byte, instruction/account and payload hash.
Eight further official read-only requests refresh genesis, thirteen accounts,
rent330, blockhash/fee, simulate this unsigned packet and reread accounts/genesis.
Simulation succeeds at **454162246**, `sigVerify:false`, CU
**19134**: payer zero, original source **123463973087**,
exact 330-byte virgin multisig SHA
`13c303dd102029bb90ec0f13c7938ee3d3eec7f7ebcb33a8558d11249359807e`,
unchanged Config/zero-System treasury and one actual inner System createAccount
under instruction 1. Finalized reread **454162247** confirms all
thirteen actual accounts unchanged: payer and each guardian 1 SOL, source
**122466309727**, candidate still absent.

Nineteen new read-only requests total: three initial observations, eight for an
initial separate-refund draft, eight for the final atomic proposal. The earlier
215-byte/one-zero-signature standalone-refund simulation also passed (fee 5,000,
simulated payer 2,336,640), but that two-phase proposal is **superseded and must
not execute**. Its different refund 997,658,360, evidence and unpublished documents
remain preserved under the same evidence directory. Only the final atomic
**997,663,360** return is proposed for authorization. No new application suite,
Rust/Bank/SBF build, private access, signature, submission or fund movement.
Prior seven Node groups/creation simulation and earlier runtime remain retained,
not rerun. Syntax checks are not application tests.

This restricts exposure of the **originally funded** payer balance: after the
return instruction, only creation rent remains. It does **not** introduce an
immutable gross-debit argument in Squads; unsolicited third-party credits can
increase what an instruction can debit. With no extra credits, a higher inclusion
creation fee cannot draw the returned amount: the transaction fails and rolls
back the return/creation, leaving at most the network fee charged. Fresh exact
image/Config-zero-fee/rent/network-fee/balance/absence/genesis checks remain
mandatory; detected changes stop, no refill/repricing/automatic retry. Uncertain
submission permits status reads only. This is the stated own-exposure basis of
the proposed scope extension (a net-cost basis instead of the former gross-debit cap), not an
inferred weakening of D-042's current scope.

Next obtain approval only for the additional atomic return and changed envelope,
then adapt/review the executor, refresh all gates, verify both actual signatures,
simulate, submit once and independently reconcile source credit, payer zero and
whole committed multisig. Do not ask again for the unchanged 4/6 profile. No live
authority comes from this proposal. M4 open/unwaived, stopped drafts untouched;
M5 preparation/public NOT READY/PIV deployment NOT AUTHORIZED. All 199 pinned
production/client/dependency/toolchain/artifact inputs remain unchanged. Root
publishes reviewed integration only; preserve
`/tmp/piv1-squads-create-execution-20261019-a`, all superseded/inspection records
and the 2-GiB reserve.

## Retained Squads creation plan and unsigned Testnet simulation

Takeover baseline `0b1a19e0b9878b01949733e083137d9459de04e5` was clean as jerem;
main stays `e8f33f3`, Task 2.3 `3677fee`. The new offline
[Squads creation planner](../clients/cli/squads-create-plan.cjs), focused tests,
null example and append-only [usage](../clients/cli/README.md) prepare one explicit
proposed profile. Production/economics, previous clients, SDK/dependencies,
toolchains and artifacts are unchanged. Source references are retained interface
provenance, not external deployed-source equality or a new provenance gate.

Root's first new Node execution passes seven groups plus template/null CLI.
Finite property checks cover all 720 member-list permutations with fixed explicit
createKey, independent full-u64 decimal cost arithmetic, literal 219-byte Borsh and
619-byte legacy cursors, roles/global privilege unions, strict partial/schema/
alias/profile handling and three actual synthetic CLI reports. Four actual-input
CLI reports across attempts A/B retain the public identities and observed contexts,
unknown then known network fee. B's pair uses observed 10,000 lamports and has
identical unsigned packets:
two zero signature slots, seven static keys, six native roles, one create instruction,
no ALT or budget instruction. Declared observations alone never prove readiness.

Thirteen unique official Testnet RPC requests preserve expected genesis and
finalized preconditions at 454151979. The Squads allocated image remains 980,096 bytes,
SHA `95d0811d25f9df7d21f230e34ce93fcb37d22a9b4fe1365f07cd339e9ad165f1`;
canonical ProgramConfig has creation fee 0 and the same configured treasury.
Candidate multisig `9mwto7RNokYc8n8MPtzHpubwwnKcborY2r9RnfZAScVS` (bump 255)
is absent and all seven funded EOAs have 1 SOL. This is bounded current read-only
state, not a coherent whole-cluster snapshot or future quote guarantee.

Attempt A's request for ten returned simulation accounts was rejected by the RPC
with code -32602/max 7 before program execution; no packet/product defect is claimed.
Corrected B requests five loaded roles and succeeds at slot 454154378 without any
signature verification (`sigVerify:false`). Its 330-byte simulated multisig exactly
matches the independently source-derived virgin account: 298 logical bytes plus 32
zero tail, accepted six members/threshold 4, proposed mask 7, autonomous authority,
timelock 0/rentCollector None, zero transaction/stale indices and canonical bump.
One actual simulated System createAccount CPI allocates 330 bytes/rent 2,326,640
from new payer `H2AaoG8HZKfNyZzMhDGMB8n9edviyHtJGKpPL3uYpxt4`.
Network fee 10,000 gives quoted debit 2,336,640 and simulated payer 997,663,360.
Measured CU 18,984 and loaded 980,726 bytes fit this observed default-limit attempt.
No resource/fee guarantee for a later signed transaction is inferred.

The configured treasury is absent in actual before/after snapshots but appears
as a zero-lamport, empty, nonexecutable System placeholder in simulation. It receives
no transfer/provisioning; fee 0 skips that source branch. Root's initial analysis
expected null, failed, and was corrected against raw output; original parser and
failure record remain preserved. The reviewer likewise corrected an initial compiled-CPI
expectation to the RPC's actual parsed System instruction representation, preserving
its failed analysis and original source. No simulation rerun or product change followed.
Finalized reread 454154380 confirms multisig still absent, payer and all guardians
still 1 SOL, Config and external program/image unchanged. Unsigned simulation does
not prove actual signatures/control, submission, committed creation or replay.

The [exact public proposal](PIV1_TESTNET_SQUADS_CREATION_PLAN.json) contains roles,
profile, immutable payload/packet, actual quote/evidence and proposed maximum total
payer debit 3,000,000 lamports (0.003 SOL). It is NOT AUTHORIZATION. Next ask explicit
founder approval for this one Testnet create action. Before any future signing,
refresh genesis/image/Config treasury+zero fee/rent/network fees/balances/absence
and blockhash; preserve body/roles/profile and the cap, simulate/verify signatures,
submit once and reread actual state, with no automatic uncertain resubmission.
Creation must not fund treasury, refill wallets, execute PIV or transfer authority.
Accepted six-guardian/4-of-6 economics are unchanged; the detailed new profile awaits
approval. One-VPS keys remain logical signers rather than independent custody.

Evidence:`/tmp/piv1-squads-create-preparation-20261019-a`; frozen writer/static/source
oracles, actual tests/CLI reports, all raw RPC attempts, B outputs, root and separate
analysis remain preserved. Earlier local compatibility/host/Bank/SBF results are
retained, not rerun. M4 open/unwaived; stopped operation/drafts untouched. M5
preparation, public NOT READY, PIV deployment NOT AUTHORIZED. Reviewed integration
only; main unchanged. Preserve evidence and 2-GiB reserve; no private files, signing,
submission, fund movement or authority transfer occurred in this checkpoint.

## Retained authorized Testnet identities and wallet funding — D-041

The founder explicitly authorized seven new disposable Testnet-only keypairs
(six guardian candidates and a distinct payer), then funding at most 1 SOL each
from `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`: at most 7 SOL plus
network fee. [D-041](PIV1_DECISIONS.md#d-041--confirmed--seven-testnet-identities-and-bounded-wallet-funding)
narrowly supersedes earlier no-key/no-signing restrictions for this scope only.
Root created the keys privately once after separate review, owner-only storage
outside Git; no private material or private-file hashes enter this register.
Generation covered these seven keys once: no regeneration or overwrite. The
initial cumulative 7-SOL funding authority is consumed, not a refill or standing
permission to spend the source balance; future transfers need their own scope.
[Public identity setup](PIV1_TESTNET_IDENTITY_SETUP.json) records all seven public
keys and the actual funding result. One VPS provides logical signers, not
independent custody or current Squads membership.

Funding C is **FINALIZED_SEVEN_TESTNET_WALLETS_FUNDED**. Exactly one real
509-byte legacy System-only transaction credited 1,000,000,000 lamports to each
of seven actual destinations. Signature:
`5kEaV6CxjV849zviEw43r5vdKRhB5JSFmX37SCw4GkLXsUeXDWDwvp1Cs6K9CqMenR54T2BbiuXVS2nTDTJRuo4g`.
Transaction slot 454148652; fresh balance observation slot 454148659. Transfers
total 7,000,000,000 lamports, fee 5,000. Authorized source balance moved from
129,466,314,727 to 122,466,309,727 lamports, exactly transfers plus fee. The new
external payer `H2AaoG8HZKfNyZzMhDGMB8n9edviyHtJGKpPL3uYpxt4` is a funded
recipient, distinct from the authorized source; no other transfer was performed.

Attempts A/B signed simulations returned BlockhashNotFound before any submission
intent/send and incurred no charge. Their evidence is preserved, not represented
as successful control/runtime proof. Separately reviewed C refreshed only the
32-byte blockhash immediately before fee/signature checks and signed simulation;
that simulation returned no error and exact seven destination/source deltas.
Actual finalized transaction and fresh account rereads reconcile. Evidence root
`/tmp/piv1-testnet-identity-funding-20261019-a` retains public authorization,
key-generation/helper reviews and frozen hashes, A/B expiry records, C delta review,
raw transaction, post-funding accounts, result and publication receipt. These are
key-generation and bounded wallet-funding results, not PIV lifecycle execution,
new application tests/builds, M4 criterion evidence or a new compatibility audit.

Squads has **not** been created; no PIV program/deployment or authority change
occurred. The accepted six-guardian/4-of-6 requirement remains unchanged. Key/fund scope
does not approve the exact new multisig creation/configuration profile, including
proposed timelock0/rentCollectorNone, or authorize its creation/config transactions. Actual multisig, PIV ID, slot permutation,
recipient/governance vault indices, initial pause and KIF anchor remain OPEN.
A funded payer is not an exact multisig/deployment budget. Existing retained
compatibility/artifact/source and historical conditional rent limits are unchanged.

Next prepare the actual Squads creation packet with these public identities,
current ProgramConfig fee/330-byte rent, zero-fee/absent-treasury condition, exact
signers/fees/funding caps and simulation; obtain separate creation authorization
before execution. No automatic creation or main publication. Main remains
`e8f33f3`, protected Task 2.3 `3677fee`; reviewed integration only. M4 open/unwaived,
stopped drafts untouched; M5 preparation, public NOT READY, deployment NOT AUTHORIZED.

## Retained founder package and dedicated Testnet setup preparation

Baseline integration `6c44989b6a77a52cc6562acabe9b3a06858f95a5`, main
`e8f33f311f427c02529108fdd39fb85691f99479`, protected Task 2.3 unchanged.
The [founder workflow](PIV1_TESTNET_FOUNDER_WORKFLOW.md) and
[public package index](PIV1_TESTNET_PACKAGE_DRAFT.json) consolidate nine existing
offline CLI interfaces, unselected public identities, retained artifact binding,
conditional initializer rent and the real-time lifecycle. The index is not a CLI
manifest and cannot sign or submit. Governed pause/unpause, guardian synchronization
and recipient-update client composition, actual snapshot acquisition, public
transport, identities/control and full funded deployment selection remain OPEN.
Initially paused configurations require governed unpause before explicit intake.

### Fresh official Testnet compatibility observations

Root actually issues 11 read-only requests to `https://api.testnet.solana.com` on
2026-10-19, expected genesis `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`.
Finalized observation bracket 454140091–454140546; accounts at 454140093, allocated
ProgramData at 454140094, config/dependencies 454140281, treasury 454140545.
Separate observations are not a coherent Bank or durable availability guarantee.

| Program role | Allocated ELF bytes | SHA-256 |
| --- | ---: | --- |
| Squads v4 |980096|`95d0811d25f9df7d21f230e34ce93fcb37d22a9b4fe1365f07cd339e9ad165f1`|
| SPL/Jito pool |1106080|`6c0cb7ef5da80a23c3ad85d7fec566f3cc17b815d428daec84bb916441a2a143`|
| Token |108600|`8190d3f7ceb6cb7a7a8d8924bff89f9f611e15ce1f806f2b6237f3311a98f697`|
| Stake |212056|`3d2d39c596ce8be2d47816b4ee5db9fc759d80fde54b08c930ad0b6daed64c2c`|

All four executable Program/state 2 and canonical loader ProgramData/state 3 bindings
are checked. Hashes match the retained Testnet images actually exercised in the
real-Squads initializer B and protected pool-call profiles below; those executions
are RETAINED, not rerun. This supports bounded unchanged-image compatibility,
not deployed-source attestation or a new public setup/lifecycle success. Squads'
upstream README documents Mainnet/Devnet; absence of Testnet endorsement is not
absence of the independently observed executable account. Jito's official deployed
program list includes this Testnet pool and mint. Public references:
[Squads](https://github.com/Squads-Protocol/v4),
[Jito](https://www.jito.network/docs/jitosol/jitosol-liquid-staking/security/deployed-programs/).

Observed pool/mint identity and supply agree; current pool epoch 1064, 864 validator
entries (maximum 10000), zero SOL deposit fee/no SOL deposit authority, stake/SOL
withdrawal 1/1000, epoch fee 4/100. Canonical withdraw PDA controls mint/reserve;
manager fee account matches mint. No selected source capacity, protected minimum,
quote, economic eligibility or full-list public transaction fit is inferred.

Canonical Squads ProgramConfig `BSTq9w3kZwNwpBXJEvTZz2G9ZTNyKBvoSeXMvwb4cNZr`
(bump 255, 144 bytes) has creation fee 0 and treasury
`69MLgFq538VoruFrD7geDRo5S1hD2stG9hU9cd32LLf5`. Treasury RPC returns NULL.
Pinned creation source checks its address and skips transfer when fee 0; this is
not a demonstrated source blocker and is not creation runtime proof. Do not fund
or provision treasury automatically. Exact creation composition/simulation and
rereads remain future preflight work. Observed 330-byte rent 2,326,640 lamports is
only six-member multisig rent, excluding fees, funding source and all PIV costs.

### Founder-requested identity setup boundary

The founder confirms no existing identities and asks the pilot to prepare six
dedicated disposable Testnet guardians and 4-of-6 Squads. This confirms intent,
not authorization to generate keys or submit. The workflow's exact proposed
Stage A covers seven keys (six guardians and separate external payer), guarded
private storage outside Git; stop after public-only manifest for review.
Stage B requires exact addresses, source-bound creation roles, fresh ProgramConfig,
rent, fee/funding caps, composition/simulation and separate transaction approval.
Proposed autonomous configuration: member permissions 7, threshold 4, timeLock 0,
rentCollector None, memo None; guardian 0 may serve createKey, external payer creator.
These proposals are not silently accepted decisions. A single VPS has logical
signer separation, not independent custody. No Devnet/replacement protocol fallback.

### New evidence versus retained execution

Fresh local static binding checks the 894,552-byte PIV candidate SHA
`e29735e1467da98ecddb1eea9fd25abaffa4a450bd899ddc137f7d8c0da35b99`, 132 unchanged
production/host inputs and retained PASS/profile/build/log identities. Profile
baseline 560ca09 is context, not a proven clean compilation commit or reproducible
build. Candidate selection/public Program ID/control remain NULL. No new application
suite, Rust/SBF build, Bank/runtime, keys/signing or live transaction occurred.
The retained synthetic caller is explicitly excluded from deployment.

Evidence root: `/tmp/piv1-m5-founder-package-20261019-a`; new raw observations and
hashes: `testnet-current/observation-manifest.json`; source/recipe binding:
`artifact-binding.json`; separate review and publication receipts remain alongside.
Prior conditional initializer rent and older suites/runtime retain their original
scopes. Source/docs/data checks are proportionate to this documentation-only change.
M4 criterion remains open/unwaived; its stopped operation/drafts remain untouched.
M5 PREPARATION only, public NOT READY, deployment NOT AUTHORIZED. Reviewed integration
only; main stays `e8f33f3`. Preserve all evidence and the 2-GiB reserve.

## Retained offline guardian registry and earned-reward inspection

Baseline integration `bb21213e5d17bc047443633840f1be0be54f9c49`, clean as jerem on
WeatherTrader2; main `e8f33f3`, protected Task 2.3 `3677fee`. Four additive client
paths: `clients/cli/guardian-inspect.cjs`, focused tests, null example and append-only
usage. Configured GPT-6.1 Sol/High writer and separate Sol/Extra High source/parser/
final-tree review; root model/speed unexposed, no configuration change. AI review
is not a professional audit. Existing production/economics, clients, dependencies,
toolchains and artifacts unchanged. Root publishes reviewed integration only.

| Mode | Supplied accounts | Bounded checks / output |
| --- | --- | --- |
| current-set | Config, registry, six ordered rewards | Existing Config decoder/topology; supplied current registry address/revision/bump and exact slot/key/revision reward binding; stored fields only. |
| earned-record | One reward | Self guardian/revision/slot and canonical PDA/bump, independent of current Config/registry/membership/Clock; stored earned balance/counters only. |

Registry is exactly210 bytes: discriminator, version/bump, u64LE revision, six keys.
Reward is exactly84 bytes: discriminator, version/bump/slot, u64LE revision, guardian,
Option<u64> activity then three u64 ledgers. None places monetary fields eight bytes
earlier and leaves eight zero allocation-tail bytes; Some0 differs from None.
Strict discriminator/version/Option/size/tail and canonical base64/metadata/address/
bump checks preserve all u64 values as decimal strings. Registry keys are distinct/
nonzero; reward slot is0..5, earned>=claimed and claimable=earned-claimed. These are
bounded standalone identities, not full Rust state validation or runtime authentication.
Current mode reuses unchanged Config validation, including canonical topology;
it requires no distribution snapshot. Earned mode does not impose current revision,
membership, activity or signer/curve conditions; it cannot classify actual retirement
from one record. Mode-specific structural-check lists describe only supplied accounts.

Summaries expose last_active_period, stored claimable, cumulative earned/claimed
and the exact cumulative_claimed source field for a future expected counter. This
is a stored observation requiring refresh, not replay-validity, available payment,
backing, solvency or claim eligibility. Current six records do not enumerate all
historical liabilities and are never summed as a global liability. No real Clock/
period/activity bitmap, membership authority, rent health, snapshot coherence/freshness,
wallet control, funding/resources or executable action is inferred. The inspector
produces no transaction or heartbeat/claim command. Separate reviewed client plans
still require independently authenticated execution inputs and source guards.

Strict unknown/duplicate/unused/malformed-known-partial/schema/identity inputs reject;
null/missing inputs give INCOMPLETE/inspection:null. Complete input gives only
OFFLINE_GUARDIAN_INSPECTION with public/deployment readiness false. Public supplied
metadata/labels/slot are not authenticated chain observations. No RPC/wallet/config/
secret access, key generation, signing, sending or new economic rule is implemented.

Actual new guarded host executions:

```sh
python3 /tmp/piv1-m5-guardian-inspect-20261019-a/node-driver.py tests
python3 /tmp/piv1-m5-guardian-inspect-20261019-a/node-driver.py template
python3 /tmp/piv1-m5-guardian-inspect-20261019-a/node-driver.py example
```

All 7 groups and both standalone commands pass on first execution. Four actual
CLI snapshot/report pairs (current-none/current-mixed/earned-none/earned-some) retain
18 small literal synthetic account records, not valid public identities, rent-backed
runtime states or globally reconciled economics. Root independently decodes all named
Config fields with retained reviewed source cursor definitions and fresh literal
registry/reward/PDA cursors; separate review uses its own parser. Every decoded field,
metadata/layout/hash/context, supplied current tuple and observed-counter summary agrees.
Finite full-width/Option/precision, malformed bytes/identities/partials, ledger and CLI
cases are checked. One report wording refinement limits earned scope to Reward84;
a malformed-partial test refinement keeps invalid fields present. Original unexecuted
drafts are preserved; no failed application test/runtime run is claimed.

All 211 frozen inputs match. Evidence root
`/tmp/piv1-m5-guardian-inspect-20261019-a` binds source/static/host/data/final-tree
reviews and publication identity. Old suites/runtime are retained, not rerun; no
Bank trace processing, Rust build, Bank/SBF or RPC is new. Preserve evidence and the
2-GiB reserve. No keys/signing, live transactions, funds, Mainnet or authority transfer.

Next assemble exact public identities/artifact/funding and the founder workflow,
then separate readiness review. Remaining live identity/control, freshness/custody,
fees/rent/funding/resources, supported profiles and M4 reservation stay OPEN.
M4 technically incomplete, criterion open/unwaived and stopped drafts untouched;
M5 PREPARATION only, public package NOT READY, deployment NOT AUTHORIZED.

## Retained offline guardian heartbeat and earned KIF claim checkpoint

Baseline integration `ddd47234ffd4ee39e1264665d0ab5d48270967ca`, clean as jerem on
WeatherTrader2; main `e8f33f3`, protected Task 2.3 `3677fee`. Additive client
`clients/cli/guardian-kif-plan.cjs`, focused tests, nullable public example and
append-only usage were written by configured GPT-6.1 Sol/High, separately reviewed
by Sol/Extra High. Root/speed unexposed; no configuration change. AI review is not
a professional audit. Old clients, production/economics, dependencies/toolchains/
artifacts unchanged. Reviewed integration publication only; main remains preserved.

| Action | Source payload | Native roles | Full bytes: shared/distinct payer | Signature slots |
| --- | --- | --- | --- | --- |
| guardian-heartbeat | `PIV1HB01`, v1, u8 slot, u8 vault; 11 bytes | 13 | 601 / 697 | 1 / 2 |
| claim-kif | `fd97ac0bca4d76aa`, u64LE amount, u64LE expected cumulative claimed; 24 bytes | 5 | 382 / 478 | 1 / 2 |

Heartbeat uses current revision/six ordered guardian keys, selected slot, current
multisig/create key and vault index. It derives six canonical reward PDAs, loader
ProgramData, Squads multisig and expected vault authority. Vault is not supplied
or signed; there is no proposal/approval or Squads CPI. Production authenticates
current authority/membership correspondence and derives the half-open 2,592,000-second
period from real Clock. Only selected reward is requested writable; selected guardian
is requested readonly signer. Program is both instruction target and native role10,
counted once. Shared fee payer makes guardian globally writable; distinct payer
leaves it readonly signer. No pause gate, payout, new liability or retroactive frozen
snapshot change occurs in this heartbeat path. Client computes no current period.

Claim takes the stored earned guardian/revision/slot tuple, positive exact u64
amount and explicit u64 cumulative-claimed counter, independent current membership.
It derives Config/reward/KifSOL PDAs; all four isolated state/source/destination
roles are writable, guardian signs and is fixed destination, System is readonly.
No current registry/other guardians, Clock, pool, round, principal/pending/escrow/
operations account is supplied. Retired/inactive guardians retain prior earned rights;
pause does not block these claims. Production checks individual/global accounting,
claimable/backing/rent, replay/counter and checked arithmetic, then exact transfer/
state effects. Client does not infer available amount, backing, fees or success.
No arbitrary payout, activity/reward creation, carry consumption or HWM reset.

Direct transaction plans support on-curve external signer declarations only; one
zero64 signature when payer=guardian, two otherwise. Production System-owned PDA
wallet signing by CPI remains supported within its recorded profile, but this
planner supplies no such caller/Squads signing composition. Unselected heartbeat
member keys have no blanket curve constraint. Actual owner/data/control, current
identities/authority, reference blockhash/slot/height and CU/heap/loaded requests
remain unverified. Declared complete inputs yield only OFFLINE_PLAN_ONLY; missing
values produce INCOMPLETE/plan:null. Strict unknown/duplicate/unused/malformed
partials, identities/aliases, byte/u64/resource bounds and unsupported CLI reject.
No wallet/config/secret read, key generation, signing, send or arbitrary destination.

Actual new guarded host executions:

```sh
python3 /tmp/piv1-m5-guardian-kif-plan-20261019-a/node-driver.py tests
python3 /tmp/piv1-m5-guardian-kif-plan-20261019-a/node-driver.py template
python3 /tmp/piv1-m5-guardian-kif-plan-20261019-a/node-driver.py example
```

All 7 groups and both standalone commands pass on first execution. Four complete
actual synthetic CLI manifests/stdout reports are retained, independently decoded
by root and separate reviewer against literal pre-client source oracles. Complete
packet headers/zero signatures/key/program union/requested and global privileges,
three resource selectors, payloads/PDAs and hashes agree. 207 frozen inputs match.
One draft design size estimate was corrected before implementation; original design
retained. Known-partial direct-signer validation was tightened before execution,
with the first unexecuted module draft preserved; no test/runtime failure. Evidence root
`/tmp/piv1-m5-guardian-kif-plan-20261019-a` binds static/source/host/wire/final-tree
reviews and publication identity. No old Node suite, Rust build, Bank/SBF, Solana
runtime, RPC, live activity/claim or wallet-control proof is new. Older results
retain their individual scope. Preserve all evidence and the 2-GiB reserve.

Next complete readable guardian-registry and earned-reward/counter inspection and exact identities,
funding/artifact/founder workflow, then independent readiness review. Current Config/
distribution inspection does not expose every earned-reward input by itself.
Public package NOT READY: live state, selected identities/control, actual funding/
fees/rent/resources and M4 reservation remain OPEN. M4 technically incomplete,
criterion open/unwaived, stopped drafts untouched; M5 PREPARATION only, deployment
NOT AUTHORIZED. No keys/signing, live transactions, funds, Mainnet or authority transfer.

## Retained offline delayed-withdrawal leg client checkpoint

Baseline main/integration `e8f33f311f427c02529108fdd39fb85691f99479`, clean as
jerem on WeatherTrader2; protected Task 2.3 `3677fee`. One explicitly configured
GPT-6.1 Sol/High writer adds only `clients/cli/withdrawal-plan.cjs`, focused tests,
null example and append-only usage. Separate Sol/Extra High review binds source,
actual CLI evidence and final staged tree. Root/speed unexposed; no global config
change. AI review is not a professional audit. Main remains at baseline; root
publishes reviewed integration only.

| Action | Exact native data | Shared/distinct nonsigner roles | Actual full CLI bytes |
| --- | --- | --- | --- |
| initiate-withdrawal-leg | `PIV1IL01`, v1, u32LE validator index; 13 bytes | 24 / 25 | 1,030 / 1,063 |
| finalize-withdrawal-leg | `PIV1FL01`, v1, u64LE existing-leg index; 17 bytes | 23 / 24 | 1,001 / 1,034 |

Both derive temporary metadata/Stake PDAs from literal `withdrawal-leg`/
`withdrawal-stake`, u64LE round sequence and u64LE leg index. Initiation's declared
next index is not in its payload; production reads it from current round state.
A competing successful initiation requires refreshed declarations. Finalization
accepts an existing leg, including out-of-order ready legs. Full-width values
encode exactly but do not establish valid counters or eligibility. Initiation
adds source/pool withdraw PDA; finalization instead adds canonical Stake History.
All native roles are nonsigner; only the external declared fee payer occupies
one zero 64-byte slot. Shared manager/referrer is one role; distinct referrer
stays readonly, and initiation/finalization writable matrices stay separate.
Three budget selectors 2/1/4 encode explicit resource requests, not measured
sufficiency. Full packets fit the retained 1,232-byte cap without ALT.

Strict schema/unknown/duplicate fields, unsupported CLI values, malformed known
partials, non-null unused action inputs, invalid keys/aliases and wrong resource
ranges reject. Missing inputs give INCOMPLETE/plan:null, complete declarations
only OFFLINE_PLAN_ONLY; public/deployment readiness false. No RPC/wallet/secret
configuration, signing/send path or arbitrary destination/amount/minimum exists.
Reference blockhash/slot/height are unverified declarations, not replay protection,
current blockhash lifetime or selected public identities/control.

Production requires unpaused WithdrawalActive, matching current round, normalized
custody, rent/owner/authority checks and current pool epoch/supply. Initiation
supports only active-validator sources satisfying exact list index/vote/suffix/
canonical source, priority/preference, balance, flags/lockup and dynamic minimum.
It derives maximum-safe fill, fee/burn, snapshot/current floors, protected variant24
and residual HWM; immediate deactivation/metadata recording are atomic. Client
selects no quote, optimizer, amount, minimum or authenticated candidate.

Both temporary PDA prefunds become pending before current actual rents are advanced
from OperationalSOL. They are not caller rent payments or historical yield.
Finalization's real Stake withdrawal proves inactivity against runtime Clock/History;
no elapsed-epoch guess or public cooldown deadline is emitted. Complete Stake value
enters fixed escrow; original recorded Stake/metadata advances return operations,
metadata excess enters pending. Ambiguous Stake surplus above original advance plus
current delegation rejects. Cooldown reward is later-cycle yield, not this round's
payout; loss or protected-value failure records recovery without lowering HWM.
Finalization closes metadata and may complete funding only under exact target/
leg/count predicates; settlement remains separate. RecoveryRequired means stop/report,
with no invented governed exit or partial beneficiary payout.

Actual new executions, using the retained pinned Node/SDK and resource guard:

```sh
python3 /tmp/piv1-m5-withdrawal-plan-20261019-a/node-driver.py tests
python3 /tmp/piv1-m5-withdrawal-plan-20261019-a/node-driver.py template
python3 /tmp/piv1-m5-withdrawal-plan-20261019-a/node-driver.py example
```

All 7 groups plus both standalone commands pass on first execution. Four complete
synthetic manifests/reports are retained from suite subprocesses. Root's independent
Python shortvec/base58/SHA256/Ed25519-PDA audit and separate source-bound byte audit
check complete packet/signature/header/key/role/privilege/resource/native data and
hashes. These are host wire/source results, not new Solana runtime or real staking.
Old suites and runtime results retain their prior individual scope; no new RPC,
Rust build, Bank/SBF, dependency/toolchain/artifact/production/economic change.
Freeze binds 204 inputs. Evidence root
`/tmp/piv1-m5-withdrawal-plan-20261019-a` records guards, source/static/actual-wire/
final-tree reviews and publication identity. Preserve attempts/evidence/2-GiB reserve.

Next prepare guardian heartbeat and earned-claim commands, then exact identities,
funding/artifact/founder workflow and readiness review. Dynamic source availability,
quotes, actual rent/funding/fees/resources/control remain OPEN; this client does
not close those blockers. M4 technically incomplete, stopped criterion open/unwaived
and drafts untouched. M5 PREPARATION only, public NOT READY, deployment NOT
AUTHORIZED. No keys/signing, live transactions, funds or authority transfer occurred.

## Retained D-040 main publication checkpoint

The founder explicitly requests main publication of all already validated work.
D-040 covers the ten reviewed integration commits after `a524cc6` through
`78ab8a4`, plus this reviewed authorization/checkpoint documentation, by normal
fast-forward. The [decision](PIV1_DECISIONS.md#d-040--confirmed--publication-of-reviewed-m5-preparation-to-main)
and `/tmp/piv1-main-publication-20261019-a/history-audit.json` identify exact
commits, retained review trees and hashes. Root verifies actual resulting local/
remote main and integration refs; Git and the evidence directory's
`publication.json` record completion/identity. Protected Task 2.3 stays `3677fee`.

Only six canonical documents are newly edited in this publication turn; all ten
existing implementations are integrated unchanged. No application test/build/
Solana runtime/RPC is rerun, and prior evidence retains its individual scope.
No production/economic/dependency/toolchain/artifact change, founder acceptance,
M4 closure or criterion waiver is inferred. M4 remains technically incomplete,
criterion open/unwaived; M5 PREPARATION only, public NOT READY, deployment NOT
AUTHORIZED, stopped drafts untouched. The main/integration-only statements above
and below retain historical scope and are superseded only for this bounded sequence.
Future work returns to reviewed integration checkpoints until new main authority.
Next: withdrawal-leg and guardian/claim commands, exact funded artifact/founder
workflow and separate readiness review before any future live authorization card.

## Retained distribution preparation and completion client checkpoint

Baseline integration `5a76a0646bd3e1c36018e639e388c7e3fc406e4c`; main `a524cc6`,
protected Task 2.3 `3677fee`. [Usage](../clients/cli/README.md) adds an offline
`distribution-plan.cjs --manifest PATH` / `--template` planner and null manifest.
Four client paths (module/test/example/append-only usage) were written by an
explicitly configured Sol/High agent and separately reviewed by Sol/Extra High.
Production/economics, old clients, Rust, dependencies, toolchains and ELFs are
unchanged. Root model/speed stay unexposed; no global setting changed. Separate
AI review is not a professional audit.

The explicit action selects only the supplied public declaration profile. Common
program/fee payer/protocol/context/resources are required; preparation additionally
requires CURRENT registry revision/six guardian slots, withdrawal an explicit u32
validator index/source Stake address, and settlement the FROZEN revision/six slots/
two recipients. Integration takes none of those action-specific contexts. Non-null
unused inputs, malformed known partials, duplicates/unknown JSON fields, invalid
identities/aliases and unsupported values reject. Missing values give INCOMPLETE/
plan:null; complete values give only OFFLINE_PLAN_ONLY. No implicit signer/input,
RPC, wallet/config/secret read, key creation, signing or sending is implemented.

| Action | Native payload | Shared/distinct native roles | Actual full CLI bytes |
| --- | --- | --- | --- |
| prepare-liquid | `PIV1PD01`, v1, 9 bytes | 26 / 27 | 1,092 / 1,125 |
| prepare-withdrawal | `PIV1PW01`, v1, u32LE index, 13 bytes | 28 / 29 | 1,162 / 1,195 |
| settle | `PIV1SD01`, v1, 9 bytes | 27 / 28 | 1,125 / 1,158 |
| integrate-pending | `PIV1IP01`, v1, 9 bytes | 19 / 20 | 861 / 894 |

Every native role is nonsigner; only a distinct external fee payer occupies one
zero 64-byte signature slot. Exact flags preserve readonly protocol/list accounts,
current preparation reward records and frozen settlement writable rewards/recipients.
Preparation has registry + six current rewards + Clock; withdrawal adds Stake and
explicit source. Settlement has Clock, two frozen recipients and six frozen rewards,
with no registry. Integration adds Clock only. Canonical reward seeds preserve
`guardian-reward`, guardian bytes, u64LE revision and u8 slot; no sorting/remapping.
Guardian wallets are not native signer roles: fee-payer/guardian and external
recipient/guardian overlap remain supported. Native roles and payer remain distinct.

References and resource requests are unverified declarations: three selectors
2/1/4 encode the existing CU/heap/loaded ranges, not measured public sufficiency.
Largest packet is 1,195 bytes, 37 below the 1,232-byte cap; this fitting profile
needs no ALT or dependency change. No quote, source capacity, validator-list match,
gross yield, target, technical minimum, exact payout/integration value, due time or
eligibility follows from encoding. Index spans u32 including zero; revisions span
u64 and six ordered slots have no blanket curve restriction. Production authenticates
actual current or frozen tuples and all custody/pool/Clock facts.

Source guards preserve unpaused valid lifecycle, ten days from successful preparation
rather than settlement, and the separate 24-hour retry after valid insufficiency.
No-yield liquid evaluation leaves PIV state/clocks unchanged without snapshot/event;
withdrawal no-yield rejects ZeroTarget. Authenticated insufficient preparation writes
only its timestamp/event without a round or new ten-day clock. Withdrawal preparation
queries Stake minimum; it creates no leg, burns no tokens and deactivates no stake.
Settlement requires EscrowFunded and fully finalized target/legs, pays frozen net
beneficiaries and credits KIF under preserved fee/carry/HWM guards, or records recovery
without payments. Integration requires Settled, adds full contribution value to HWM
while moving remaining physical custody once, and completes to Idle without staking.
All outcomes remain unknown to this tool; RecoveryRequired means stop/report.

Root executes only three new frozen guarded phases:

```sh
python3 /tmp/piv1-m5-distribution-plan-20261019-a/node-driver.py tests
python3 /tmp/piv1-m5-distribution-plan-20261019-a/node-driver.py template
python3 /tmp/piv1-m5-distribution-plan-20261019-a/node-driver.py example
```

All 7 groups pass on first execution. Eight complete synthetic CLI manifests and
stdout reports from suite subprocesses are retained. Root's independent Python
base58/Ed25519/SHA256/shortvec decoder and separate review reconstruct exact actual
wires and PDAs against independent source/role matrices. Full-width index/revision,
slot order, current/frozen isolation, aliases, missing/invalid inputs and resource/
CLI paths are checked; these are finite host domains, not economic runtime coverage.
Evidence root `/tmp/piv1-m5-distribution-plan-20261019-a` binds 83 source/tool/
evidence inputs, design/static/actual-wire/final-tree reviews and guarded receipts.
Pinned Node 24.19.0 / SDK 1.98.4, retained socket-denial filter, 512-MiB Node heap,
monitored 2.5-GiB RSS+swap and 2-GiB disk reserve. No new RPC/Rust build/Bank/SBF or
old suite run; previous results remain retained. No live state/control/resource,
funding/fees, M4 completion, founder acceptance or deployment authority is inferred.

Next prepare withdrawal-leg and guardian/claim commands plus exact funded artifact/
founder workflow and readiness review. M4 criterion remains open/unwaived, stopped
drafts untouched; M5 PREPARATION only, public package NOT READY, deployment NOT
AUTHORIZED and reviewed integration only. No new main-publication authority.

## Retained protected historical-principal SOL client checkpoint

Baseline integration `7216a6b58428bb8e17836e9f9acfcfe0a324c220`; main `a524cc6`,
protected Task 2.3 `3677fee`. [Usage](../clients/cli/README.md) adds
`principal-stake-plan.cjs --manifest PATH` and `--template`. Three new client files
plus append-only README were written by bounded Sol/High and separately reviewed
by Sol/Extra High. Production/economics, old clients, Rust, dependencies, toolchain
and ELFs are unchanged; actual root model/speed remain unexposed, global settings
unchanged. Separate AI review is not a professional audit.

The sole action converts explicitly requested already recognized historical SOL.
It does not recognize, integrate or stake pending contributions. Public program/
fee payer/protocol/context/resources and amount/minimum are explicit declarations;
missing input gives `INCOMPLETE`/`plan:null`, known invalid input rejects, complete
input gives only `OFFLINE_PLAN_ONLY`. Strict duplicate/unknown JSON and canonical
public keys/decimal strings reject unsupported inputs without secret/config reads.
Positive amount spans 1..u64MAX; explicit caller token-base-unit minimum spans
0..u64MAX. A minimum larger than native lamports is syntactically valid: the units
differ and the client has no quote. Zero adds no caller strengthening but production
still enforces its Config-derived protected minimum and positive minted output.

The exact native payload is `PIV1SP01`/v1/u64LE amount/u64LE caller minimum, 25 bytes.
There are 19 shared or 20 distinct manager/referrer native roles; all are nonsigners.
Writable indices are 0/3/7/10/14/16/17, plus 18 only for distinct referrer. List stays
readonly; canonical pool withdraw authority is always final, derived under the
fixed official pool program from `[pool, "withdraw"]`, not caller-selected. Sole
outer signer is the declared fee payer. Production signs principal SOL internally
for protected pool variant 25; the client builds no speculative pool CPI, Squads
approval or extra guardian/Clock/Rent/Stake account.

Required live prerequisites stay explicit: unpaused valid Idle and bound custody,
amount within recognized/backed historical SOL, normalized economic custody,
current authenticated pool epoch/total/supply, permissionless zero-fee SOL deposit
(valid parsed 0/0 or 0/N), positive output meeting max(Config floor,caller minimum),
exact CPI observations, no loss of even one lamport in historical book value and
no HWM breach.
Only historical asset-unit ledgers change; pending/HWM/rent/quarantined native
Token balances/KIF liability/carry and unrelated state are preserved. No amount
optimizer, quote, current book value, eligibility or full state validator is added.
A rounding-rejected amount remains queued; no guard is relaxed to force staking.

Root actually executes only these new guarded phases:

```sh
python3 /tmp/piv1-m5-principal-stake-plan-20261019-a/node-driver.py tests
python3 /tmp/piv1-m5-principal-stake-plan-20261019-a/node-driver.py template
python3 /tmp/piv1-m5-principal-stake-plan-20261019-a/node-driver.py example
```

All 7 groups pass on first execution. The suite retains actual complete shared/
distinct synthetic CLI inputs/outputs for separate review. Shared full wire is
877 bytes/22 static keys, distinct 910/23; both headers `[1,0,14]`, one zero
64-byte signature slot and three explicit resource requests (selectors 2/1/4).
Independent root Python and separate review bind literal source roles/flags/
payload, canonical PDAs, raw legacy shortvec/keys/budgets/amount/minimum and hashes.
Boundary values include full-width amounts/minima and zero minimum; protocol
sharing, protected/native fee aliases, strict partial/schema/resource/CLI negatives
are covered. These are finite host/wire results, not live execution/resource/control
proof. The source error guide is finite/nonexhaustive, not an observed diagnosis.

Evidence root: `/tmp/piv1-m5-principal-stake-plan-20261019-a`; design/source/static/
wire/execution/final-tree review receipts and 67-input freeze are retained.
Pinned Node 24.19.0 / SDK 1.98.4 and unchanged Linux socket-denial guard, 512-MiB Node
heap, monitored 2.5-GiB RSS+swap/2-GiB disk reserve. No RPC/Rust build/Bank/SBF or
old suite was rerun. Previous production/local results remain retained evidence.

All reports leave quotes/effective minimum/minted output/book values/eligibility,
fees/rent/funding and public state/control/resources unverified or unknown. M4
criterion stays open/unwaived; stopped drafts are untouched. M5 PREPARATION only,
public package NOT READY, deployment NOT AUTHORIZED, reviewed integration only.
Next prepare remaining distribution/claim operator plans, then exact funded artifact/
founder workflow and separate readiness review before a future live approval card.
No new main authority, secret/key/signing, live operations, funds or authority change.

## Retained offline Config and distribution inspection checkpoint

Baseline integration `454fc5988f523693c1cb401a37d794d3c80e7200`; main `a524cc6`
and protected Task 2.3 `3677fee` remain unchanged. [Usage](../clients/cli/README.md)
adds `state-inspect.cjs --snapshot PATH` and `--template`. Four new client files
plus append-only usage were written by bounded Sol/High, separately reviewed by
Sol/Extra High. No production/economic/Rust/dependency/toolchain/ELF change; previous
initializer/funding/intake modules and suites are unchanged.

Explicit supplied Config and ActiveDistribution envelopes produce only offline
inspection; null/missing required inputs stay INCOMPLETE with no inspection.
Known malformed input rejects. Strict JSON/canonical base64, public identities, exact
1014/891-byte allocation, discriminator/version/initialized flags, strict bool/
Option/phase tags, zero migration reserve/tail and named canonical PDA/bump
bindings are checked. This is a finite byte/identity subset, not the Rust economic
validators. Both Config timestamp Options and the 88-byte completion-summary
Option shift all following fields; every u64/i64 remains a decimal string. All
named fields and stored guardian slots are exposed; frozen/current recipient and
registry bindings are separate. No computed custody, book valuation, next action,
claimability or live Clock deadline is emitted.

Root executes the new focused suite and six standalone CLI phases once each:

```sh
python3 /tmp/piv1-m5-state-inspection-20261019-a/node-driver.py tests
python3 /tmp/piv1-m5-state-inspection-20261019-a/node-driver.py template
python3 /tmp/piv1-m5-state-inspection-20261019-a/node-driver.py example
python3 /tmp/piv1-m5-state-inspection-20261019-a/node-driver.py fixture
python3 /tmp/piv1-m5-state-inspection-20261019-a/node-driver.py bootstrap
python3 /tmp/piv1-m5-state-inspection-20261019-a/node-driver.py withdrawal
python3 /tmp/piv1-m5-state-inspection-20261019-a/node-driver.py settled
```

All 7 groups pass on first execution. A draft guardian-revision inequality oracle
was corrected before execution; no production defect or failed run is claimed. Tests cover the four Config Option combinations crossed with
both summary shapes, full-width signed/unsigned boundaries, strict malformed/
partial inputs, padding versus reserve, identity/bump/reference negatives and
no false full-semantic validity claim. Root and reviewer independently decode
all fields from four pairs extracted directly from retained real-pool stdout
`/tmp/piv1-bank-smoke-real-pool-run-20261018-a/runtime.stdout` (558,238,168 bytes,
SHA256 `f6eb3fed9c2fe21016025f50e2595275684212648e55b26001c0d97d50693058`).
Both compare actual CLI reports across bootstrap, active withdrawal, settlement
and completed Idle. The repository fixture is byte-exact to the final supplied
pair (fixture SHA256 `0bdafa7694994c6ed66e5d48ae45dd1cf996455a9becfe6db9754e42e8c2b8f6`).
Final stored HWM is 121,955,000,003, historical SOL 200,000,002, historical tokens
111,608,750,001, pending zero and earned KIF liability 216,149,757. Config has
998 payload bytes plus 8-byte discriminator/8 zero tail; completed distribution
883 plus discriminator, with no trailing slack. Context labels do not authenticate
these synthetic local observations as public Testnet PIV1 accounts.

Evidence root: `/tmp/piv1-m5-state-inspection-20261019-a`. Design/static/fixture/
execution/all-field/final-tree receipts and a 69-input freeze preserve review.
Pinned Node24.19.0, existing SDK1.98.4, unchanged socket-denial/resource guard;
512-MiB Node heap, monitored 2.5-GiB RSS+swap and 2-GiB disk reserve. No new RPC,
Rust build, Bank/SBF or prior client suite was executed; old results are retained.
Separate AI review is not a professional audit. Root model/speed unexposed,
global settings unchanged.

All reports keep provenance/coherence/freshness/custody/rent health/full Rust state
validation false or unknown; fees/funding/resources/valuation/eligibility remain
unknown. Public readiness and deployment authorization stay false. Next prepare
protected principal-staking/remaining operator plans and exact funded artifact/
founder workflow. M4 remains technically incomplete, criterion open/unwaived and
stopped drafts untouched. Reviewed integration publication only; no main authority,
secrets/keys/signing, live operations, funds or authority changes are inferred.

## Retained contribution and initial-bootstrap client checkpoint

Baseline integration `b4827e09dc5092469afbd7fceb9ee6cc08cd4b6c`; main stays
`a524cc6`. [Client usage](../clients/cli/README.md) now documents exactly three
additive offline actions: `contribute-sol`, `contribute-jitosol` and
`bootstrap-initial`. Four client files are new/updated; prior initializer/funding
code/tests/templates, production/economics, Rust, dependencies, toolchain and ELFs
are unchanged. Bounded Sol/High writer and separate Sol/Extra High review were
explicit; root model/speed remain unexposed, global settings unchanged.

Each action uses an explicit public manifest, never an inferred identity/action.
Missing required fields return `INCOMPLETE`/`plan:null`; malformed known fields,
non-null unused action inputs, unsupported aliases and unknown/duplicate JSON keys
reject. Complete declarations yield only `OFFLINE_PLAN_ONLY`. Positive u64 amounts
are decimal strings; bootstrap has no caller amount, value or governance input.
Context is unverified and must be refreshed before any future signed step.

SOL uses native `PIV1DS01`/v1/u64LE, 17 bytes and 6 accounts. JitoSOL uses
`PIV1DJ01`/v1/u64LE, 17 bytes and 8 accounts. The source is an explicit existing
legacy Token account, ATA or otherwise, possibly off-curve. The owner signs;
arbitrary authority-account ownership is supported except PIV/internal restrictions
and exact Token-owned 355-byte multisig. A delegate-only signer is unsupported;
self-delegate allowance can still matter. Neither source nor owner state/control
is authenticated by this tool. Both actions require unpaused valid bindings and
coverage of both old pending obligations; intake is not Idle-only. They record
only the requested pending increment, with no new withdrawal/reward right or HWM change.

Initial bootstrap uses `PIV1IB01`/v1, 9 bytes and 18/19 accounts according to the
actual configured shared/distinct receiver shape. PIV authority is a native
nonsigner; only outer fee payer signs. Production derives all recognized pending
amounts and gross pool book value from current authenticated Config/protocol/Clock,
then transfers custody to principal and updates initial history/HWM. Initial
unpaused Idle/zero history, normalized custody, nonzero recognized pending and
current epoch/supply constraints remain mandatory/unverified. Positive units with
floored book value zero are valid. No Squads approval, caller valuation, staking,
pool/Stake CPI, later integration or replay support is implied.

All three explicit resource requests are required: client ranges 1..1,400,000 CU,
32,768..262,144 heap bytes in 1,024 increments and 1..8,388,608 loaded bytes. They
are request ranges for this client, not full cluster limits or measured public
sufficiency. The single legacy packet contains selectors 2/1/4 budget requests and
one native action. Actual global signer/writable union is checked independently
from requested native roles, including token-owner writable escalation as fee payer.
No ALT is required for this fitting profile; zero signatures are not real control.
The finite error guide is nonexhaustive source guidance, not a live error/state decoder.

Root actually executed each frozen phase once:

```sh
python3 /tmp/piv1-m5-intake-plan-20261019-a/node-driver.py tests
python3 /tmp/piv1-m5-intake-plan-20261019-a/node-driver.py template
python3 /tmp/piv1-m5-intake-plan-20261019-a/node-driver.py example
```

All seven groups pass on first execution, zero failures/skips; guarded elapsed
3.880 seconds. Literal codecs/roles/PDAs, 14 positive u64 values per intake, actual
one/two signer unions, both bootstrap shapes, explicit resource domains and
strict partial/schema/alias/CLI paths are covered. Eight CU/loaded combinations
are encoded; 225 aligned heap choices are validated without claiming 225 runtime
executions. The supplied null example produces no plan. Three complete synthetic
CLI manifests and exact stdout reports are retained for independent inspection:

| Actual retained CLI action | Native bytes/accounts | Zero signature slots | Full wire bytes |
| --- | --- | ---: | ---: |
| SOL, separate fee payer | 17/6 | 2 | 504 |
| JitoSOL, owner also fee payer | 17/8 | 1 | 474 |
| Initial bootstrap, shared receiver | 9/18 | 1 | 828 |

Root's separate Python decode checks legacy headers/shortvec/static keys,
all zero 64-byte slots, instructions, amounts, budget bytes, flags and file/wire
hashes against source-derived expectations. Separate review checks the same
retained evidence without Node rerun. Other supported fee/receiver forms execute
in focused SDK tests; the independent pre-execution arithmetic gives 408/504 SOL,
474/570 Jito and 828/861 bootstrap bytes, with its assumptions recorded separately.
The table above is the three retained actual CLI artifacts, not public transactions.
No Solana program execution, signature verification, cluster submission, actual state
eligibility, fee/compute/loaded consumption or founder identity/control is proved.

Freeze binds 52 source/tool/evidence inputs, including 17 direct action source pins
and unchanged reused helpers. A draft guard key (`packets` versus actual `plan`)
was corrected before first execution; no failed Node run or production change.
The retained guard denies sockets, caps Node heap to 512 MiB and sampled group RSS+swap
2.5 GiB, and preserves 2 GiB free disk. Bank-specific virtual-AS cap is omitted for
V8 and receipts accurately record inherited unlimited AS. Maximum sampled RSS+swap
was 236,793,856 bytes; minimum free was 20,072,071,168 bytes. Prior initializer 11,
funding 7 and production host/Bank/SBF/runtime results remain retained, not rerun.
No new RPC/build/install/cleanup occurred.

Evidence: `/tmp/piv1-m5-intake-plan-20261019-a`; guarded outputs in
`/tmp/piv1-bank-smoke-intake-plan-{tests,template,example}-20261019-a`.
The suite diagnostic points to the three retained public-only manifests/reports.
Git and `publication.json` identify reviewed integration-only publication.

Next prepare readable current-state inspection and protected principal-staking/
remaining operator plans, then an exact funded/artifact workflow. Live identities,
source/Config/custody/protocol facts, fee/rent/funding, resource sufficiency and the
complete founder workflow remain OPEN. No founder economic decision is needed for
independent preparation. Public package NOT READY, deployment NOT AUTHORIZED;
M4 remains technically incomplete with its stopped criterion open/unwaived. No
stopped drafts were inspected/resumed, secrets/keys/signing accessed, live transaction,
fund movement, authority transfer or new main-publication authority occurred.

## Retained conditional initializer rent checkpoint

Baseline integration `9418d9c9b7eb8e3da10dd8b7a07dff53e717bd36`; main remains
`a524cc6`. [Client usage](../clients/cli/README.md) now includes an additive offline
funding report. This is a **conditional zero-prefund rent ledger**, not an actual
funding shortfall, complete wallet requirement, peak liquidity or deployment budget.
Existing initializer code/tests/template, all production/economics, Rust, dependencies,
toolchains and ELFs remain unchanged. One bounded Sol/High writer and separate
Sol/Extra High critical review were used; root model/speed remain unexposed.

Root made exactly three HTTPS batches / eighteen logical READ-ONLY requests to
`https://api.testnet.solana.com`: genesis/slot before, fourteen
[getMinimumBalanceForRentExemption](https://solana.com/docs/rpc/http/getminimumbalanceforrentexemption)
queries at finalized, then genesis/slot after. Both genesis values match official
Testnet. Slots bracket 454,098,679–454,098,682; capture completed at
2026-10-18T22:54:04.991751+00:00. Individual rent responses have no contextual slot:
these observations are not a single-bank account snapshot or perpetual quote.
No balance/control/fee/identity or state-changing RPC was performed.

The committed example preserves exact observation bytes, SHA-256
`537e702858a6a8f5d5c6c88877ba8300b690d3f2c6d4bd078b56d8636d09a0b3`.
The CLI does not contact RPC or authenticate the supplied endpoint/genesis/price
metadata. Its input digest is provenance only; root and separate review bind the
retained requests/responses/receipts. The optional prepared normalized adapter was
not used. Null observations produce `INCOMPLETE` and no monetary scenarios. Complete
observations produce only `CONDITIONAL_RENT_ONLY`; incomplete identities retain two
symbolic scenarios, without invented addresses or packet signature counts. Complete
manifests reuse the unchanged planner's actual phases/signature unions.

The named scenario assumes all sixteen valid virgin PIV targets and supported new
ALT/Squads resource addresses have no prefunds/donations. Actual target shortfall
requires fresh owner/data/balance checks and each ORIGINAL prefund separately.
Token-target excess is an internal PendingSol transfer, not a payer refund, and
cannot replace PendingSol's original rent shortfall. Provisioned recipients and
existing multisig/program/governance prerequisites remain separate OPEN items.

| Conditional rent quantity, lamports | Shared manager/referrer, 34 roles | Distinct receivers, 35 roles |
| --- | ---: | ---: |
| Sixteen PIV target floors | 25,384,760 | 25,384,760 |
| ALT final 568-byte floor | 3,535,680 | 3,535,680 |
| Temporary buffer funded, later refunded to creator | 8,569,960 | 8,737,600 |
| Stored transaction retained | 8,514,080 | 8,681,720 |
| Proposal retained | 3,931,920 | 3,931,920 |
| Gross rent-payer outflow, before fees | 49,936,400 | 50,271,680 |
| Aggregate account rent held after creator refund | 41,366,440 | 41,534,080 |
| Required payer post-initializer residual, not spent rent | 650,240 | 650,240 |

ALT create funds 934,720 at 56 bytes; extend adds only 2,600,960. Stored creation
funds 1,168,400 at 102 bytes, then only the delta to final size. The buffer closes
AFTER stored funding and refunds its entire actual balance to the creator. Under
the supported guards creator and rent payer differ; that refund cannot reduce
payer gross outflow. Stored/proposal/ALT/PIV balances remain held through this
plan, not burned or automatically reclaimed. Recipient vaults each require an
existing 650,240 floor, with actual balance/shortfall/provisioning OPEN and excluded
from these packet outflows. The separate payer residual is not another cost.

Root actually executed each fixed phase once:

```sh
python3 /tmp/piv1-m5-funding-plan-20261019-a/node-driver.py tests
python3 /tmp/piv1-m5-funding-plan-20261019-a/node-driver.py template
python3 /tmp/piv1-m5-funding-plan-20261019-a/node-driver.py observed
```

All seven focused groups pass on first execution, zero failures/skips; guarded
suite elapsed 4.159 seconds. Tests use independent literal irregular prices,
32 conservation cases for both variants, growth/refund/residual flows, eight
complete manifests with actual one/two/three signer unions and fee-payer aliases,
partial-known alias regression, integer/schema/missing-input domains and actual
CLI subprocesses. The template has null prices/variable metadata; the historical
CLI matches root's separately derived integer oracle and remains incomplete for
42 identity/choice fields, with null actual fees/funding/peak/deployment costs
and readiness false.
Draft symbolic-role, unrelated-null test-oracle and template-wrapper corrections
preceded execution; no failed Node run or production defect is claimed.

The source/tool/evidence freeze binds 51 inputs. The same reviewed socket denial,
512-MiB Node heap, sampled 2.5-GiB group RSS+swap and 2-GiB disk reserve apply;
Bank-specific virtual-AS cap is omitted for V8, accurately recorded as inherited
unlimited AS. Sampled maximum RSS+swap was 262,615,040 bytes; minimum free space
20,076,953,600 bytes. New execution is only public read-only observations and
focused Node host validation. Old initializer11/production host/Bank/SBF/runtime
results are retained, not rerun. No build/install/cleanup occurred.

Evidence: `/tmp/piv1-m5-funding-plan-20261019-a` contains raw RPC records,
source/design/static/evidence/final reviews, independent arithmetic and publication
receipts. Raw Node outputs are in
`/tmp/piv1-bank-smoke-initializer-funding-{tests,template,observed}-20261019-a`.
Git and `publication.json` identify reviewed integration-only publication.

Next prepare contribution/bootstrap client commands and readable state/error
inspection, then remaining operators and an exact funded/artifact workflow.
Actual public identities/control, account validity/prefunds, fees/prioritization,
wallet requirements, peak/operational liquidity, recipient/governance provision
and deployment/ProgramData costs remain OPEN. No founder decision is needed for
independent command preparation. Public package NOT READY, deployment NOT
AUTHORIZED; M4 technically incomplete with its stopped criterion open/unwaived.
No stopped drafts were inspected/resumed; no secrets, keys/signing, live transaction,
fund movement, authority transfer or new main-publication authority occurred.

## Retained public-input offline initializer checkpoint

Baseline integration `a0f785b6dc321c8aca776fb4cdf522aae3176f41`; main remains
`a524cc6`. [The client](../clients/cli/README.md) now accepts an explicit public
manifest and derives native315 initialization, Squads buffer/create/approvals/
execute and ALT create/extend instruction drafts. Four bounded client files are
new/updated; production, economics, Rust, historical transport tests/tools,
dependencies, toolchains and ELFs are unchanged. Routine Sol/High writer and
separate critical Sol/Extra High review were explicit; root model/speed are not
exposed, and settings were unchanged.

Every identity and initializer choice is declared, including fee/rent payers,
multisig/create key, creator/executor/four approvers, six guardians/permutation,
indices, recipients, pause and anchor. Null/missing fields return `INCOMPLETE`
with no packets; malformed/unsupported declarations reject. No synthetic fallback
or founder choice is silently selected. A complete declaration yields only
`OFFLINE_PLAN_ONLY`, never public/deployment readiness. All ordinary outer signers
must be on curve in this client profile; that is not proof of wallet control or a
new protocol restriction on program-mediated governance.

The planner validates full-width decimal u64/i64 fields, raw-byte member ordering,
canonical PDAs and the sole supported manager/referrer collapse (34/35 roles).
The stored compact message remains lookup-free. Actual compiled signer/privilege
unions determine every packet's one/two/three zero-signature slots and adaptive
upload chunk lengths. Each emitted packet undergoes SDK roundtrip/decompilation
and the 1,232-byte bound. Final v0 requests 1.4M CU, 256-KiB heap and 8-MiB loaded
bytes based on retained initializer B; these are requests, not measured public
consumption or a budget guarantee for arbitrary declarations.

ALT create/extend plans contain exactly sixteen derived targets. The lookup
account used for compilation is explicitly hypothetical: current owner, authority,
active state, exact content, successful creation/extension, SlotHashes eligibility
and execution strictly after the actual final extension slot remain OPEN.
Declared recent-slot/reference-slot coherence uses BigInt; no freshness is inferred.
Each future signed step requires independently refreshed blockhash/validity and
account context, especially after approvals/timelock. No bundle is send-ready.

Root actually executed these three frozen commands, each once:

```sh
python3 /tmp/piv1-m5-public-plan-20261019-a/node-driver.py tests
python3 /tmp/piv1-m5-public-plan-20261019-a/node-driver.py template
python3 /tmp/piv1-m5-public-plan-20261019-a/node-driver.py example
```

First suite: 11/11 groups pass, zero failures/skips, 17.817 seconds. It covers
18 full literal ABI/role plans, all 720 permutation codecs, integer boundaries,
buffer commitments/reassembly, ALT encoding, signer unions, wire reconstruction,
1,232/1,233-byte adjacent behavior, strict schema/alias negatives and an actual
complete synthetic public-manifest CLI subprocess. Standalone template matches
the committed nullable example; the example reports 42 missing fields and no
packets. Complete synthetic output remains readiness false. These are host-wire
and input-validation results, not application-runtime or cluster proofs.

Source/command freeze binds 33 inputs, including 22 direct client source/SDK pins,
pinned Node24.19.0/web3.js1.98.4 and unchanged guard helper. Socket denial,
512-MiB Node heap, sampled 2.5-GiB group RSS+swap and 2-GiB disk reserve apply.
The Bank-specific virtual-address cap is omitted for V8's reservation; actual
inherited RLIMIT_AS is unlimited and receipts explicitly record that distinction.
A draft hardcoded guard-receipt field was corrected before execution; no failed
Node/test run occurred. Maximum sampled RSS+swap was 273,764,352 bytes; minimum
free space across phases was 20,082,081,792 bytes. No Bank/SBF/build/RPC or old
suite execution occurred. Prior real-image/runtime evidence is retained.

Evidence: `/tmp/piv1-m5-public-plan-20261019-a`, including writer/static/evidence/
final review, freeze and root receipts. Raw outputs and guarded receipts are in
`/tmp/piv1-bank-smoke-public-planner-{tests,template,example}-20261019-a`.
Git and `publication.json` identify reviewed integration publication.

Actual public identities/control, governance/account observations, ALT lifecycle,
current fees/rent/funding, exact artifact selection, other operator commands and
founder workflow remain OPEN. Account byte sizes are planning values, not rent
quotes. Next prepare remaining operator workflow/state inspection/funding without
inventing identities or economic choices; no new founder decision is required for
independent preparation. Public package NOT READY, deployment NOT AUTHORIZED,
main publication not authorized. M4 remains technically incomplete with the stopped
criterion open/unwaived; its operation/drafts were not inspected or resumed.
No keys/signing, live transaction, fund movement or authority transfer occurred.

## Retained Testnet pool-call compatibility checkpoint

Baseline integration `3c3589d6f55bde7b497e9f5a8299bc4c194a900c`; main stays
`a524cc6`. The existing exact `positive_withdrawal_fee_production_lifecycle`
profile and all Rust/oracles/dependencies/ELFs are unchanged. Root reused reviewed
AB executable `96407683b96a24ca18928ff7854736db82c98f2048ca8a62cd9b9fc0107d2ae0`
after nine current Cargo/fixture/vendor inputs matched both its original profile
and source freeze, its original build/log/review/locked graph matched, and a fresh
copy was byte-verified. This turn ran NO compiler, SBF build or dependency build.
The separate reviewer approved source-bound reuse; this is retained build evidence,
not a new reproducible build. Routine writer Sol/High and critical review
Sol/Extra High were explicit; root model/speed remain unexposed, settings unchanged.

Root actually ran once:

```sh
python3 /tmp/piv1-m5-real-pool-20261018-a/driver.py reuse
python3 /tmp/piv1-m5-real-pool-20261018-a/driver.py run
```

The run is the exact named test, with five `PIV_LIFECYCLE_*` image path/hash/length
triples, scrubbed environment, no network sockets, one thread and unchanged resource
guards. It passed on its FIRST execution in 52.029 seconds with empty stderr and
no guard stop. Initial draft compiler branches were preserved unexecuted; the final
driver supports reuse/run only. One draft receipt-prose correction clarified
"no dependency-build execution"; runtime library code naturally executes.

| Loaded role | Exact executed image SHA-256 | Bytes |
| --- | --- | ---: |
| PIV | `e29735e1467da98ecddb1eea9fd25abaffa4a450bd899ddc137f7d8c0da35b99` | 894,552 |
| Synthetic governance caller | `073a31d24c7b6b3cd1ba0b72ae677afb541d9287b80529167f0b173c14f3d4bc` | 63,424 |
| Retained observed Testnet pool | `6c0cb7ef5da80a23c3ad85d7fec566f3cc17b815d428daec84bb916441a2a143` | 1,106,080 |
| Retained observed Testnet Token | `8190d3f7ceb6cb7a7a8d8924bff89f9f611e15ce1f806f2b6237f3311a98f697` | 108,600 |
| Retained observed Stake, equal to pinned 5.1.0 | `3d2d39c596ce8be2d47816b4ee5db9fc759d80fde54b08c930ad0b6daed64c2c` | 212,056 |

The raw Rust fixture/summary still prints historical `Token8.0.0`/`SPLpool2.0.3`
recipe strings. They are NOT deployed-version/source attestations. The wrapper's
explicit five artifact identities, actual ProgramData payloads and independent
review identify execution; raw output was not rewritten or relabelled in place.
No new RPC was performed. Prior public observations, initializer B and host/SBF/
caller/runner suites remain retained evidence in their original scopes.

Actual production initialization/intake/bootstrap precede protected deposit
variant 25: 100 SOL becomes 100,000,000,000 token units at the fixture's initial
1:1 ratio. Declared external reserve transfers and actual maintenance produce
yield. Prepared distribution freezes fee1/1000 and its target. Two protected
variant24 calls execute the following independently checked outcomes:

| Leg | Input tokens | Manager fee | Burned tokens | Delegated lamports |
| --- | ---: | ---: | ---: | ---: |
| 0 | 4,587,921,256 | 4,587,922 | 4,583,333,334 | 5,000,000,000 |
| 1 | 3,303,328,743 | 3,303,329 | 3,300,025,414 | 3,600,027,724 |

Separate ceiling fees total 7,891,251 token units, one above the aggregate ceiling;
actual manager credit, burns/mint supply, pool accounting and source/destination
Stake bytes match. Real Stake rejects premature finalization, then permits
out-of-order finalization at local epoch14. Original rents return exactly:
4,565,760 Stake plus 5,442,720 metadata; four temporary accounts close.

Net available 8,700,027,724 lamports pays HTFP 6,376,417,834 and team 2,107,460,131,
credits earned KIF liability 216,149,757, and retains two net dust lamports. Fixed compound remains
2,109,545,454. After pending integration, Idle HWM equals historical value
121,955,000,003 with historical SOL 200,000,002 and tokens 111,608,750,001; pending
and next-cycle yield are zero. KIF liability is earned, not claimed by this profile.
The existing explicit three-lamport reserve appreciation remains necessary in this
fixture; it is not natural yield, a reserve policy or an altered HWM guard.

Root's streaming audit and a separate complete-map/CPI/event audit verify 7,890
account records / 108 full maps, 55 transaction/commit pairs (50 distinct plus five
replays) and 118 CPIs. There are 32 successful maps and 18 fee-only failures;
five identical replays add no fee. All 19 real PIV event payloads are checked, including
successful inner attempts whose outer transaction later fails. These are unchanged
historical outer-failure checks, not the stopped internal-callee-failure criterion.
Root's first analysis parser incorrectly selected every large account as immutable,
including epoch sysvars. Its preserved assertion failure was corrected to the exact
five programs and their ProgramData references; monetary/state checks were retained
and the corrected parser passed. No application defect or failed runtime occurred.

Observed CU: initializer/max 1,064,915; protected deposit 191,702; two withdrawals
559,470 / 556,777. These use the existing 1.4M-minus-nonce limit / 256-KiB heap.
The unsigned legacy maximum is still 1,544 bytes, not a public packet. Loaded-byte
statistics are not emitted by this historical harness; no new 8-MiB/full-list or
complete governance budget proof is inferred. The separate real-Squads initializer
B packet/resource evidence retains its own 963-byte/730,009-byte-list scope.

Fixture boundaries remain: synthetic pool/Stake genesis and a 155-byte two-entry validator list,
synthetic caller at the Squads ID (not the real Squads image), synthetic Rent 6,960,
Clock/epoch warps, three canonical capability features active at local slot zero,
inactive genesis EpochRewards, unsigned signatures and local ProgramData slot-zero
headers (external authorities locally None). The synthetic zero SOL deposit fee is encoded 0/1; the separately observed public
encoding was 0/0. This run proves the bounded zero-fee behavior, not byte-identical
public configuration. The 100-SOL donation and three-lamport appreciation are declared
stimuli. This is compatibility of exact retained images
on the supported economic path, not execution on a coherent current public pool,
source equivalence, real approval/recipient control or combined public usability.
Do not rerun every old profile or invent extra image-equality prerequisites.

Evidence: `/tmp/piv1-m5-real-pool-20261018-a`; raw trace and guarded receipt:
`/tmp/piv1-bank-smoke-real-pool-run-20261018-a`. Raw SHA-256 is
`f6eb3fed9c2fe21016025f50e2595275684212648e55b26001c0d97d50693058`
(558,238,168 bytes). A streamed non-account projection feeds the unchanged existing
summary oracles; it does not substitute for the separate full-map audit. Frozen
inputs: 23 files, five artifacts, ten tools, four evidence inputs and ten tool aliases.
Runtime sampled peak group RSS+swap was 61,464,576 bytes, minimum free space
20,093,988,864 bytes; preserve the 2-GiB reserve and all prior evidence.

Next prepare usable public transaction/ALT lifecycle, identities, budget and founder
workflow, followed by independent readiness review including M4's open reservation.
Current pool fields/availability and image identities need freshness checks before
an exact live package. No new economic decision is required for independent
preparation. Public package NOT READY; deployment NOT AUTHORIZED; reviewed integration
publication only. No cleanup/install, keys/signing, public transaction, funds or
authority transfer, new main authority or founder acceptance is inferred. The stopped
M4 operation/drafts were not inspected, resumed or rerouted; its criterion is unwaived.

## Retained real Squads initializer compatibility checkpoint

Baseline integration `ffe054d5702ad143ce55a1a7a9ecf8e234274c68`; main remains
`a524cc6`. The new [isolated Bank profile](../validation/genesis-bank-runtime/tests/real_squads_initializer.rs)
uses unchanged native315 PIV ELF plus exact Squads/Token images extracted from the
retained Testnet ProgramData observations. Pool image/account data are present;
no pool or Stake instruction executes. Historical genesis/lifecycle sources are
unchanged; only the production test module declaration is appended. No Cargo,
production, economic, allocator, dependency, toolchain or ELF change occurred.

Root actually executed two targeted `genesis_production --no-run` builds with
`--locked --offline --jobs 1`, both with no compiler diagnostics, and two exact
`real_squads_initializer::real_squads_native_initializer_success_only` runs.
Attempt A failed: eight setup/approval entries succeeded, then Token reported
`unsupported BPF instruction` after 49 CU. The assertion stopped before a final
CPI/account dump: no final rollback map, Executed state or complete initializer
success is inferred from A. Its original source, build, driver and raw trace are
preserved under the evidence root and the separate `...-20261018-a` build/run dirs.

Read-only ELF/cached-runtime inspection found the Token `sol_get_sysvar` import
and Bank 4.2.0's feature-gated registration. The exact failing PC was not traced.
B changes only the synthetic capability profile from empty to canonical
`CLCoTADvV64PSrnR6QXty6Fwrt9Xc6EdxSJE4wLRePjq`, using the existing genesis helper.
It asserts the exact singleton feature, canonical Feature-owned account and enabled
syscall at root/child/every step; full maps preserve that account. No image or success
oracle was substituted. One new READ-ONLY official Testnet batch (two RPC requests:
genesis and feature account) verifies the cluster and observes activation slot
316,748,256 at context slot 454,084,266. This is separate from the thirteen retained
initial RPC requests and from local synthetic activation at slot zero.

Corrected B passed its first build and first exact run (2.847 / 8.270 seconds),
with empty runtime stderr. Its nine distinct unsigned successful entries create
and extend a 1,447-byte buffer, create transaction index 19, create an Active
proposal, register four approvals, and execute actual Squads -> PIV -> System/Token.
No buffer/proposal/transaction or PIV target is injected into genesis. Root's
independent raw parser verifies 461 account records / ten complete maps, nine
transaction/commit pairs, 45 CPI records, packet bytes, exact account deltas,
approval bytes, original rent, fee/refund totals and all sixteen created targets.
Final `Executed` is directly reread; `Approved` during CPI is an inference from
the unchanged PIV guard and pinned source, without a mid-CPI account dump.

| Actual B packet | Bytes | CU |
| --- | ---: | ---: |
| Buffer create / extend | 1,215 / 992 | 17,384 / 12,053 |
| Transaction from buffer / proposal create | 421 / 383 | 66,948 / 14,466 |
| Four approvals | 341 each | 9,726 / 10,208 / 10,707 / 11,331 |
| Full v0 governance execute, three budget instructions | 963 | 1,016,484 |

Every packet includes two 64-byte zero signature slots. Setup uses the default
200,000-CU / 32-KiB heap profile; final execute selects 1,400,000 CU, 262,144-byte
heap and 8,388,608 loaded-byte ceiling. Actual execute loads 3,833,006 bytes,
including the 730,009-byte list. This is a successful selected budget, not its
minimum or whole-Testnet compatibility. The final 963-byte prefix includes the
loaded-data limit in addition to the two illustrative budget instructions in the
older 955-byte host case. Only the outer message uses the seeded warmed ALT.

Synthetic payer 222 pays 90,000 transaction fees plus 11,741,520 buffer rent,
11,664,960 stored-transaction rent, 5,387,040 proposal rent and 34,779,120 PIV rent:
gross debit 63,662,640 lamports. Creator 91 receives the full buffer-rent refund;
that is not a refund to payer 222. These use synthetic Rent 6,960 and must not be
quoted as the current public funding envelope. The final transaction bytes remain
unchanged while its proposal becomes Executed. No effect-once/replay test is claimed.

Multisig 4/6, timelock zero, PIV authority/vault and warmed ALT are explicit genesis
inputs. Clock, local deployment-slot-zero loader headers and Rent are synthetic;
external upgrade-authority bytes remain observed, PIV authority is synthetic.
Retained pool/mint/list/reserve/manager observations span different old slots.
There is no real signing, wallet/recipient-control proof, multisig/ALT creation,
nonzero-timelock passage, pool/Stake CPI, source-equality attestation or live operation.
Compatibility of these Squads/Token images is established only for this initializer
path; other required external calls remain open. M4's stopped criterion is unchanged.

Evidence root: `/tmp/piv1-m5-real-squads-20261018-a`, including both source freezes,
original-attempt preservation, guarded commands/logs, image/input pins, new read-only
RPC, root raw audit and separate review receipts. B executable SHA-256:
`2224c4d734b0428a3399e520e081e4025401828249eceb1455b32d5588a72966`.
Both builds reuse the existing locked dependency cache; no full fresh reproducible
build is claimed. No old host/SBF/caller/runner/AB suite was rerun. New ordinary
primary-source reads are pinned in `upstream/sources.json`; no installation,
cleanup, secrets, keys/signing, public transaction/deployment or authority transfer
occurred. Python's generated helper bytecode was preserved outside Git in the evidence
root. Routine writer Sol/High and critical reviewer Sol/Extra High were explicit;
root model/actual speed remain unexposed and no global configuration changed.
Next establish supported pool-call compatibility, then identities/funding/workflow
and independent release review. Public package NOT READY; no founder decision is
needed for that independent preparation. Deployment still requires an exact reviewed
package and separate explicit authorization. Reviewed integration publication only.

## Retained native initializer transport checkpoint

Continuation baseline: clean integration `21cd68e5c02def1a9620320e126e6a3dcd7fa013`;
main stays `a524cc6`, protected Task 2.3 `3677fee`. This task adds
[the native tool](../validation/genesis-transport/production-initializer.cjs) and
[ten regression groups](../validation/genesis-transport/production-initializer.test.cjs)
without modifying the historical tool/tests, Rust production, dependencies or ELFs.

Root ran these commands once, with pinned Node 24.19.0/web3.js 1.98.4, explicit
`PATH=/usr/bin:/bin`, `LC_ALL=C`, `TZ=UTC`, `NO_DNA=1`:

```sh
/home/jerem/.local/piv1-toolchains/node-v24.19.0-linux-x64/bin/node --test validation/genesis-transport/production-initializer.test.cjs
/home/jerem/.local/piv1-toolchains/node-v24.19.0-linux-x64/bin/node validation/genesis-transport/production-initializer.cjs
```

The first execution passed **10/10**, no failures/skips/stderr, in 18.628 seconds;
the first CLI passed **16 cases** in 2.925 seconds. Tests use independent literal
315-byte IN01/account/privilege oracles, all 720 codec permutations, signed-i64
and every-u8 decoding boundaries, selected reward-PDA/permutation/recipient
cases, strict truncation/alias/privilege/buffer commitment negatives and adjacent
ALT/packet limits. Unknown or operational CLI arguments reject. No new PBT
framework or dependency was added. Separate review corrected one draft size
oracle before execution: the stored native payload gains two bytes, while the
outer execute instruction retains its eight-byte selector. There was no failed
execution. Historical default eight-case JSON still matches its exact golden;
the historical fifteen-test suite was not rerun because two recipient-source-pin
cases bind an older codec. Those checks remain unchanged retained evidence,
not disabled current-native gates.

| Actual encoded packet/payload | Distinct manager/referrer | Shared manager/referrer |
| --- | ---: | ---: |
| Stored compact native message | 1,480 | 1,447 |
| Direct legacy create, calculated only; SDK refuses serialization | 1,862 | 1,829 |
| Buffer create / extend / create from buffer | 1,215 / 1,025 / 421 | 1,215 / 992 / 421 |
| Outer legacy execute, no prefix / illustrative prefix | 1,400 / 1,448 | 1,367 / 1,415 |
| Outer v0 execute, no prefix / illustrative prefix | 940 / 988 | 907 / 955 |
| Active proposal create / each of four approval plans | 383 / 341 | 383 / 341 |

All feasible packets are actual SDK serialized/decompiled bytes, including two
64-byte zero signature slots. Fee and inner rent payer are the same synthetic
key 222, distinct from executor/guardian 91. AB used a separate fee payer 242
and three signatures: do not label these packets as the same transport or add
signature overhead again. Governance vault 7 is fixed; selected recipient vault
witnesses and permutation-derived rewards match native source. The stored Squads
message has no lookups/ephemeral signers; only the synthetic, uncreated outer
ALT holds the sixteen writable targets. The 1,400,000-CU / 262,144-byte heap
prefix is illustrative sizing, not a selected or measured full-governance budget.

The schema plans for buffer upload, proposal create (`draft=false`), four distinct
approvals (`memo=None`) and execute bind pinned Squads source/IDL, not deployed
Squads execution. They do not prove permissions, actual 4/6 approval, timelock,
proposal consumption/replay, real signatures, rent/refund/funding or ALT creation,
authority, warm-up and lookup lifecycle. Current wire feasibility is established
only for this synthetic host profile; the public package is still NOT READY.

Bounded official-source research obtained no source/build attestation for the
three observed Testnet pool/Token/Squads images. Official
[verified-build guidance](https://solana.com/docs/programs/verified-builds)
warns versions can differ by cluster and scopes remote verification to Mainnet;
[Squads' deployment list](https://github.com/Squads-Protocol/v4/blob/main/README.md)
names Mainnet/Devnet. Neither fact proves Testnet unsupported. Three public
build-status endpoints were inaccessible through the browser; no metadata or
attestation-absence result was obtained. Existing artifact compatibility remains
OPEN, with no demonstrated new ABI defect. A reproducible source-equality proposal
is one way to establish provenance, not a newly imposed full-build gate before
permitted functional compatibility preparation.

New evidence: `/tmp/piv1-m5-native-transport-20261018-a` contains baseline and
toolchain hashes, writer/static review freezes, exact commands/stdout/stderr,
execution receipts, source-bound report and bounded provenance research.
No new chain RPC, Rust/SBF build, application runtime, simulation, signing,
key creation, installation, deployment, fund movement or authority transfer
occurred. Prior 13 RPC observations and 619+1/eight host gates, caller 15,
runner 66 and AB remain retained within their original scopes. Routine agents
were requested as Sol/High and critical review as Sol/Extra High; root runtime
model remains unexposed. No configuration was changed. Main publication is not
authorized for this new work. The M4 criterion remains OPEN/unwaived and the
stopped operation/drafts were not inspected, retried, executed or rerouted.

The observed-environment section below is the retained initial read-only
assessment, not a fresh network observation or an assertion that this new task
ran no host tests.

## Observed public environment

Thirteen read-only RPC receipts from `https://api.testnet.solana.com` and local
decoding are retained in `/tmp/piv1-m5-readiness-20261018-a`. The observed genesis
is `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`, matching the official
[Solana genesis reference](https://github.com/solana-labs/solana/blob/master/sdk/src/genesis_config.rs).
RPC reported `4.4.0-beta.1`, epoch 1063; contextual reads span slots
454,072,540–454,074,464. These are separate observations, not a coherent single-slot
snapshot or an invocation of production account authentication.

The official [Jito deployment list](https://www.jito.network/docs/jitosol/jitosol-liquid-staking/security/deployed-programs/)
and observed accounts agree on the fixed program/pool/mint below. The direct
document fetch returned HTTP 403; the browser read succeeded and is retained.
The official [Solana transaction upgrade page](https://solana.com/upgrades/larger-transaction-sizes)
reports v1 active on Testnet with 4,096-byte transactions; legacy/v0 remain 1,232
bytes. The observed Feature-owned `txv1aq4pp281K9um3tnPgkfX8UqtFT6wcVW3hNezGLL`
records activation slot 437,276,256. This does not prove this project's client,
wallet, Squads composition or signatures support v1.

The retained PIV ELF has `e_flags=0` (SBPFv0). The official
[SBPFv3 deployment upgrade page](https://solana.com/es/upgrades/sbpfv3-programs)
identifies SIMD-0500 gate `B8JJXCy5amZyWG9r7EnUYLwzXSXTxG7GZ1qZ1qggo83g`;
its observed account was absent at slot 454,074,464. No activation was observed
for that identified gate. General deployment-format compatibility is not proved;
recheck relevant features before exact artifact selection. No toolchain migration
is authorized by this observation.

## Finite readiness matrix

Current authority is D-049/D-050 plus the latest bounded offline checkpoint. Numeric chain/runtime entries below are retained observations, not fresh RPC or repeated runtime evidence.

| Requirement | Existing evidence | Missing proof and next permitted action | Blocks public testing? |
| --- | --- | --- | --- |
| M4 reservation | Supported local deliverable accepted by D-049 with its internal-callee-failure reservation; technical criterion remains OPEN_UNWAIVED. [Closure review](PIV1_M4_CLOSURE_STATUS.md). | Carry the reservation into final readiness and authorization; do not retry/rephrase/reroute/execute stopped operations or drafts. No repeated founder A/B choice is needed. | Must remain disclosed; exact live package and separate authorization are still required. |
| Official cluster and Jito topology | Fixed IDs exist on verified Testnet. Pool update epoch 1063; nine-decimal mint supply equals pool supply; default lockup; reserve/manager identities and derived withdraw PDA decoded. [Identity guards, lines 109–163](../programs/piv1/src/integrations/jito_identity.rs#L109). | Refresh coherent dependencies before any future exact package. Fixed identities and compatible serialized prefixes do not attest deployed binaries. | Initial identity prerequisite observed; freshness and compatibility remain open. |
| Deployed external artifacts | Observed Stake equals pinned 5.1.0; retained Squads/Token pass initializer B, and actual retained pool/Token pass unchanged protected25/24 fee lifecycle with mint/burn/transfers/maintenance. | Bounded supported-call compatibility is established. Refresh identities/current fields for the exact package and assess provenance/residual risks; no source equality, whole-cluster equivalence or automatic dependency change follows. | Local supported-call compatibility CLOSED in scope; exact public package remains OPEN. |
| Deposit and withdrawal regimes | Observed SOL deposit fee 0/0, no SOL deposit authority; stake withdrawal fee 1/1000, no pending change or preferred withdrawal vote. Production requires permissionless zero-fee SOL deposits and protected SPL variants 25/24. [Deposit, lines 35–47](../programs/piv1/src/integrations/jito_deposit.rs#L35), [withdrawal, lines 19–34](../programs/piv1/src/integrations/jito_withdrawal.rs#L19). | Actual retained images execute the synthetic zero-deposit-fee/1/1000-withdrawal-fee path with exact postconditions. Public epoch, quote, preferences/authorities and source availability still need fresh construction/execution checks. Do not change economics to fit a fixture. | Bounded fee semantics established; public availability remains dynamic. |
| Supported withdrawal source and rent | List has 864 records in 730,009 allocated bytes. Index 75 candidate matches PDA, vote, Stake owner, authorities, list balance, flags zero and nondeactivation. Runtime minimum delegation observation is 1,000,000,000 lamports. [Source guards, lines 86–133](../programs/piv1/src/integrations/jito_withdrawal_preparation.rs#L86). | Reobserve source priority, capacity, current rent/funding and dynamic token minimum at construction/execution. Only Active validator sources are supported; no transient/reserve/removal/preferred fallback. Candidate is not a permanent selected source or successful CPI quote. | Availability condition remains dynamic. |
| Wire format and signatures | D-043 actually finalizes the exact668-byte/two-signature atomic return+Squadscreation; both real Ed25519 signatures, all eight balances and330-byte state are independently checked. Prior PIV client/Bank evidence remains retained. | This closes only external Squads creation transport. Complete remaining PIV governed operator compositions, actual ALT/resources and exact funded package; no public PIV lifecycle yet. | Creation transport CLOSED in scope; public PIV lifecycle remains OPEN. |
| Complete governance composition/resources | New offline consolidation checks 949 complete packets/963 zero slots, all 936 ELF chunks, nine existing-ALT initializer packets, two-recipient provisioning and heartbeat; seven host groups and independent literal audits pass. | Encoding/budget CLOSED for this conditional sizing profile. Prior local startup 11 entries/46 CPIs and measured initializer 992,404 CU/3,833,006 loaded bytes are retained, not rerun. No real signatures, upload lifetime or Testnet 4.4 runtime proof; direct Deploy CPI stays **INVALID_DIRECT_DEPLOY_CPI_DO_NOT_EXECUTE**. Offline resume now validates batches of 1..64, exact supplied-height margins, matched/zero chunk progress and late-conflict rejection (8 host groups/67 CLI wires); no signing/send/confirmation automation. | Artifact/bootstrap choices selected by D-049; complete version/resource/lifetime/resume/controller package remains OPEN / NO LIVE TRIGGER. |
| Real governance consumption and recipients | Retained Testnet observations show exact ALT16 and two absent recipient vaults; no new RPC. New positive local startup omits governance vault0 from genesis and all 13 maps: 14 genuine absence records, 620 accounts, 11 successful entries and 46 CPIs. | [Composed readback](PIV1_TESTNET_GOVERNANCE_READBACK.json) now passes12 new offline tests/five CLI checks/six injected response replays, binding raw Squads bytes plus Clock to the seal; real TLS, causal before-votes proof and signer enforcement remain unproved. Missing-vault composition is CLOSED only for this Bank 4.2 profile, with no third funding. H2/G0 and all 16 source-derived states remain exact; initializer loaded bytes are now 3,832,942. Recipient fixtures and unsigned entries still do not prove live provisioning, guardian control or Testnet 4.4 execution. | Public provisioning/control and the exact release package remain OPEN; [phase plan and confirmed limited choices](PIV1_TESTNET_STARTUP_RELEASE_PLAN.md). |
| Guardian updates, recovery and founder workflow | Offline Config/distribution inspection now passes targeted byte/identity tests and four retained-snapshot field comparisons; it does not prove live custody, validity or eligibility. AA2 covers local one-seat synchronization/old earned claims; Z covers frozen/current recipients. Offline pause/release planner retains42 audited packets. New recipient-update planner adds exact12-byte/18-role current-Squads composition with21 audited unsigned packets; currentConfig changes preserve frozen round destinations. Neither proves a public vote/runtime result. Authority is current ProgramData, not historical multisig continuity. Governed recovery exit is unimplemented. | Preserve one-seat/mismatch limitations; retain the new offline one-seat PIV synchronization composition (25 audited unsigned packets), distinct from unimplemented external Squads member rotation; complete the exact funded operate/readiness/error workflow and stop conditions. Natural yield, the ten-day cadence and dynamic minimum delegation govern attainable delayed tests; no fabricated appreciation or shortened Clock. Public cooldown is not promised to equal local epoch 14. RecoveryRequired means stop and report, not an invented exit. | Exact usable package/workflow remains open. |
| Exact package identities and budget | Retained consolidation observes32 public accounts/14 rents/15 fees in41 reads/seven HTTP calls; D-049 records a later39-read/seven-HTTP preflight. Conditional H2 required 4,594,387,560 includes one 650,240 residual; headroom 102,076,760. G0 fee projection 4,815,000 includes 934 unquoted writes; creator-only refund 8,569,960 never reduces H2 need. | Full 975-row chronology reconciles; this is not complete project capital or an inclusion cap. Final blockhash validity is historical, not current or whole-upload assurance. D-049 selects exact artifact/bootstrap trust and accepts supported M4 only with reservation; the real anchor remains null. The later source+10SOL difference is [reconciled external funding](PIV1_TESTNET_EXTERNAL_SOURCE_RECONCILIATION.md), with original STOP/expectations preserved; no protocol yield, project allocation or spending authority follows. | A/B choices are confirmed. Dynamic preflight/precise spending/signing/status/confirmation controls, real Clock-before-storage/votes, complete oracle/resources/capacity and independent readiness review remain OPEN; D-049 separate exact live authorization required / NO LIVE TRIGGER. |

## Observed identities, amounts and artifact comparison

The fixed production program is `SPoo1Ku8WFXoNDMHPsrGSTSG1Y47rzgn41SLUNakuHy`,
pool `Jito4APyf642JPZPx3hGc6WWJ8zPKtRbRs4P815Awbb`, mint
`J1toso1uCk3RLmjorhTtrVwY9HJ7X8V9yYac6Y7kGCPn`; the fixed Squads ID is
`SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf`.
Observed pool links: validator list `G5N6K3qW86GSkNEpywcbJk42LjEZoshzECFg1LNVjSLa`,
reserve `CzKqc9cs4XpyG6y4peQgk3vBjPyqhktmfqaMuMBCXCqm`, manager fee
`8yoigZfzZ1nNaadumY9uPVD118225UYHTDpmjpr2nrSa`, withdraw PDA
`6iQKfEyhr3bZMotVkW6beNZz5CPAkiwvgV2CTje9pVSS`.

Candidate `8jTAUTjdd4nJ5HdnSNEhcXBSaFapy7eE9hLYG6oqtkrP` at list index 75 had
balance 280,250,066,236 and delegated stake 280,248,399,996 lamports. Its computed
native capacity upper bound was 279,247,783,356, not a production quote. Current
observed rent floors were 1,666,240 for 200-byte Stake and 1,986,280 for the
263-byte leg metadata: 3,652,520 operational lamports per new leg before other
costs. Embedded historical Stake rent metadata is separately 2,282,880 and must
not be replaced with today's rent. Final package funding/fees remain OPEN.

`artifact-comparison.json` retains complete hashes. Observed deployed allocated
ELF-image SHA-256 values are pool
`6c0cb7ef5da80a23c3ad85d7fec566f3cc17b815d428daec84bb916441a2a143`,
Token `8190d3f7ceb6cb7a7a8d8924bff89f9f611e15ce1f806f2b6237f3311a98f697`,
and Stake `3d2d39c596ce8be2d47816b4ee5db9fc759d80fde54b08c930ad0b6daed64c2c`.
The last equals local Stake; the others do not equal local pool/Token. Squads
ProgramData image hash is retained in `dependencies-decoded.json`; it has not
been established as the pinned source's deployed build.

The retained current PIV candidate is 894,552 bytes, SHA-256
`e29735e1467da98ecddb1eea9fd25abaffa4a450bd899ddc137f7d8c0da35b99`;
`retained-piv-artifacts.json` records a hash recheck, not a rebuild or deployment
selection. Exact build provenance/reproducibility and package approval remain
OPEN. The separately retained synthetic caller is local evidence infrastructure,
not production Squads or an approved deployment artifact. The exploratory
391-byte rent receipt is not WithdrawalLeg rent; the 894,597-byte rent receipt is
only illustrative PIV-plus-ProgramData-header sizing, not a full deployment budget.

## Evidence and bounded continuation

New operations were public documentation reads, thirteen read-only RPC requests,
Python data/binary decoding and an existing pinned Node 24.19.0/web3.js 1.98.4
PDA cross-check. No new tests, builds, runtime transactions, simulation, signatures,
wallet/key operations, installation, deployment, funds movement or authority
transfer occurred. Prior 619 production host tests +1 doctest/eight gates/strict
SBF, caller 15 tests/check/docs/SBF, runner 66 tests and AB remain retained evidence
within their individual source/artifact scopes, not fresh executions.

Evidence includes `baseline.json`, `founder-directive.md`, the thirteen raw RPC
receipts, `pool-decoded.json`, `dependencies-decoded.json`, `candidate-decoded.json`,
`identity-details.json`, `artifact-comparison.json`, `sdk-pda-crosscheck.json`,
`public-sources.json`, `web-official-references.txt`, `model-observation.json`,
`source-inspection.json` (eleven unchanged inputs), `observation-manifest.json`,
`retained-piv-artifacts.json` and `sbpf-deployment-decoded.json`.
One evidence-index draft attempted to parse textual web output as JSON; correcting
file selection caused no RPC/runtime rerun. No Solana MCP was available and none
was installed; official web/read-only RPC was the permitted fallback.
`HTFP_MASTER_CONTEXT.md` was unavailable in the project and `/home/jerem`; other
chat contents were unavailable. No claim is made that either was read.

Root's actual session model is not exposed. Saved global configuration reports
`gpt-6-astra`/High; routine writer/source agent requests explicitly selected
`gpt-6.1-sol`/High, and the separate final readiness reviewer was explicitly
requested as `gpt-6.1-sol`/Extra High. No observed custom-agent override or global configuration edit
is recorded. This is an observation, not proof of root model identity.

Next bounded work is deployed-binary provenance/compatibility and offline
current-native-ABI transaction/governance assembly, followed by separate review.
Do not turn the retained M4 reservation into another automatic validation loop.
A reviewed exact package, its residual-risk assessment and separate explicit
founder authorization remain required before any live Testnet deployment.


## D111 local recovery candidate complete; installation NOT authorized — 2026-11-08 UTC

[Source/ABI/evidence](PIV1_BOUNDED_RECOVERY_IMPLEMENTATION.md) locally close the implemented same-round recovery mechanism: bounded V3, actual current4of6 authorization, exact incident/loss and principal/contribution/KIF conservation. Large-list local Bank lifecycle, actual Stake immature refusal/rollback and authentic local hybrid regression PASS. This does not close public delayed-withdrawal/recovery infrastructure, real governance execution for the new actions, M4OPEN_UNWAIVED or publicM5NOT_READY. Existing D109 installation/D110 KIF results remain consumed and unchanged. The [952664B candidate installation/Idle migration proposal](PIV1_RECOVERY_V3_TESTNET_UPGRADE_PROPOSAL.md) requires separate exact founder approval, ProgramData capacity extension, fresh financial/state checks and new originals; no live trigger exists. Fees17480000/HOLD135000/reserve370000/nonce1056640 unchanged; no RPC or sensitive/live action in D111 implementation.
