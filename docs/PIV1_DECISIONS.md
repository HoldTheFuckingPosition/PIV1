# PIV1 Decision Register v0.2

## Founder scope for the independent grant review

CONFIRMED. The founder reopened D-114 for new local qualification of both recovery destinations on the November 30 ELF with genuine four-of-six Squads execution. Public D-114 stays suspended. The 15-bps direct-reserve ceiling remains approved for the Testnet trial only. KW capital of 200 SOL requires separate approval. Publication of the verified review material on main was authorized. M4 is **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. M5 overall readiness is **NOT READY**. [Review results and reproducible commands](PIV1_INDEPENDENT_REVIEW.md)

## Founder-directed local experiment on direct Jito reserve liquidity

CONFIRMED local scope for replacing the small-shortfall DEX route in strict V2. CONFIRMED for the isolated Testnet trial: 15 bps maximum total cost including Jito fees and rounding on exact historical book debit. The founder authorized the existing V2 Squads 4/6 upgrade and one genuine eligible withdrawal through integration, within 2,382,831,075 Testnet lamports from the confirmed KW address. Publication of the exact tested code and sanitized receipts follows public success. M4 is WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED. The waiver supplies no missing technical evidence. D-114 remains separate and paused. The original D-108 swap ceiling applies only to previously earned rights on already-open historical rounds. [Local implementation, results and proposed public budget](PIV1_DIRECT_RESERVE_LOCAL.md)

**Project:** HTFP Project  
**Component:** PIV1 - Perpetual Income Vault 1  
**Date:** 2026-09-08
**Purpose:** Compact source of truth for the dedicated PIV1 development chat and Codex.

## Status legend

- **CONFIRMED**: explicit current founder decision.
- **PROVISIONAL**: current implementation direction, subject to validation.
- **OPEN**: unresolved or must be measured before final implementation.
- **HISTORICAL**: older direction, no longer current.
- **REJECTED**: explicitly abandoned.

## Product and economic decisions

**D107/D108 current overlay:** the original P006 DEX exclusion is HISTORICAL for new small-shortfall distribution liquidity only. Its direct-staking and large delayed-withdrawal choices remain. P013 still prioritizes eligible received SOL; D107 extends acquisition of only the missing liquidity to a swap below1.5SOL. P023 extends outgoing-only cost treatment to actual swap execution loss. D108 fixes the combined loss ceiling at 500 bps of exact official book debit, retaining at least 9500 bps with ceiling rounding. Other cited economic predicates remain unchanged. Original table wording is retained below as historical context, not silently rewritten deployed behavior.

| ID | Status | Decision |
|---|---|---|
| P-001 | CONFIRMED | PIV1 is the first production infrastructure brick of the HTFP Project. |
| P-002 | CONFIRMED | PIV1 has its own dedicated Solana Program ID, isolated from future PIVs. |
| P-003 | CONFIRMED | Principal is intended to remain locked perpetually. Deposits create no individual withdrawal, ownership, or reward rights. |
| P-004 | CONFIRMED | PIV1 accepts SOL and JitoSOL. |
| P-005 | CONFIRMED | PIV1 uses JitoSOL as its initial staking asset. |
| P-006 | HISTORICAL | PIV1 uses direct Jito stake-pool deposit and delayed direct withdrawal. Jupiter/DEX swaps are excluded from the core V1. |
| P-007 | CONFIRMED | All beneficiary outputs are in SOL. |
| P-008 | CONFIRMED | Yield split: 59% HTFP SOL reserve; 19.5% compound; 19.5% Team Owner Pool; 2% active KIF guardians. |
| P-009 | CONFIRMED | Distribution preparation is permissionless. The caller pays Solana transaction fees and receives no automatic caller reward. |
| P-010 | CONFIRMED | Minimum interval between distribution preparations: 10 days. It is a minimum, not a maximum. |
| P-011 | CONFIRMED | The 10-day clock starts when the distribution snapshot/preparation is successfully recorded, not when final payment occurs. |
| P-012 | CONFIRMED | Only one distribution may be active. A new one cannot begin until the previous one is finalized or recovered through an authorized upgrade. |
| P-013 | CONFIRMED | SOL received from outside is used first to fund outgoing distributions; only the missing amount is withdrawn from JitoSOL. |
| P-014 | CONFIRMED | Any unused external SOL contribution becomes principal after reconciliation. Economically, the entire valid contribution increases principal; using liquid SOL for payment reclassifies an equivalent amount of historical yield left staked into principal. |
| P-015 | CONFIRMED | Direct JitoSOL contributions are incorporated into principal at the next snapshot/reconciliation, not retroactively treated as historical yield. |
| P-016 | CONFIRMED | Contributions received while a distribution is active remain in separate pending queues until finalization/reconciliation. |
| P-017 | CONFIRMED | Principal accounting and high-water mark are denominated in SOL lamports. |
| P-018 | CONFIRMED | Yield is measured using the official Jito stake-pool exchange/redemption accounting, not a DEX market price. |
| P-019 | CONFIRMED | High-water mark is not reduced after a loss. No distribution occurs until the protected principal value is recovered. |
| P-020 | CONFIRMED | All distributable calculations use integer arithmetic and conservative floors. Unrepresentable fractions never leave PIV1. |
| P-021 | CONFIRMED | Rounding dust remains non-distributed value and is reconsidered conservatively in a later cycle. It must never cause principal erosion. |
| P-022 | CONFIRMED | Network transaction fees are paid by the transaction fee payer, never reimbursed by PIV1. |
| P-023 | CONFIRMED | Jito withdrawal/protocol costs reduce the outgoing beneficiary allocation, not protected principal or the 19.5% compound share. |
| P-024 | CONFIRMED | Final beneficiary payment is atomic: all beneficiary accounting and payments succeed together or none do. |
| P-025 | CONFIRMED | No arbitrary economic minimum is required merely to protect a caller from fees; the caller chooses whether the transaction is worthwhile. |
| P-026 | CONFIRMED | The delayed-withdrawal technical minimum is dynamic. It is derived from current Rent, the Stake Program minimum delegation, current stake-pool fees/exchange accounting, source residual rules, and checked integer floors; no cluster amount is hard-coded. |
| P-027 | CONFIRMED | No permanent economic SOL reserve is maintained. Only rent-exempt/account-operational balances may remain. |
| P-028 | CONFIRMED | No deposit-cap is planned for launch. |
| P-029 | CONFIRMED | If a valid distribution attempt is below the technical Jito-withdrawal minimum, no snapshot or withdrawal is created; yield continues accumulating. |
| P-030 | CONFIRMED | After a valid insufficient attempt, another insufficiency evaluation is blocked for 24 hours. This retry cooldown does not reset the 10-day distribution clock. |
| P-031 | CONFIRMED | Malformed or otherwise failing transactions must not update the 24-hour retry cooldown. |
| P-032 | CONFIRMED | PIV1 V1 allows only one active prepared distribution; parallel distributions are excluded. |
| P-033 | CONFIRMED | PIV1 maintains a small operational SOL reserve solely to pre-fund rent-exempt temporary withdrawal accounts. Recovered rent returns to and is recycled by this reserve. |
| P-034 | CONFIRMED | The operational rent reserve is excluded from principal, yield, contribution, and beneficiary accounting. |
| P-035 | CONFIRMED | Cooldown rewards are excluded from the fixed active distribution and recorded explicitly as next-cycle yield for the normal later split. They are not principal. Recovered stake-account and temporary-metadata rent returns to the operational category and is not yield. A cooldown loss enters `RecoveryRequired` and never lowers the HWM normally. |

**19 November 2026 follow-up, PIV-01 — CONFIRMED.** Genuinely unattributable
positive excess on an authenticated withdrawal Stake account becomes protected
PIV1 principal. Collection applies this rule beginning with one lamport. The
existing treatment of separately established rewards, contributions, actual
losses and original operational rent continues. The separate HTFP wSOL vault
policy remains specific to its processor.

## KIF guardian decisions

| ID | Status | Decision |
|---|---|---|
| K-001 | CONFIRMED | Six guardian keys exist; each key corresponds to one KIF guardian. |
| K-002 | CONFIRMED | Governance threshold is 4 of 6 for pause, upgrades, key changes, recipient changes, and other program modifications. |
| K-003 | CONFIRMED | Initially, the founder may control all six wallets. Guardians will later be rotated to independent people/entities. |
| K-004 | CONFIRMED | Future guardian rotation occurs by replacing a public key in the multisig. Private keys/seed phrases are never transferred to another person. |
| K-005 | CONFIRMED | Only guardians active in the applicable KIF period earn that period's KIF allocation. Inactive guardians earn nothing and receive no retroactive compensation. |
| K-006 | CONFIRMED | When at least one guardian is active, the full available KIF allocation, including approved prior carry, is divided equally among active guardians with conservative floors. The division remainder stays in `KifSolVault` as explicit collective KIF carry; it is not assigned preferentially or moved to another economic category. |
| K-007 | CONFIRMED | KIF earnings are credited to individual claimable balances; guardians may claim later. |
| K-008 | CONFIRMED | If zero guardians are active, 50% of the available KIF allocation is compounded into principal and 50% is carried into the next KIF allocation. |
| K-009 | CONFIRMED | In every successive zero-active period, apply the 50/50 rule again to the entire available KIF pool: current net KIF allocation plus all approved prior carry. The compounded floor permanently increases protected principal; the remainder remains collective KIF carry and creates no inactive-guardian claim. |
| K-010 | CONFIRMED | A KIF activity period is exactly 2,592,000 seconds (30 days). A configuration anchor and Solana Clock `unix_timestamp` define monotonic period IDs with half-open boundaries `period_start <= timestamp < period_end`. In the first production release, an authenticated signed PIV1 heartbeat records activity for its signer only, in the current execution period. Squads votes confer no KIF activity. Activity recorded after a distribution snapshot affects only later snapshots. The program determines eligibility. D-116 supersedes the D-115 vote requirement. |
| K-011 | OPEN | Exact expansion/meaning of the acronym KIF. The identifier may remain unexplained in code until branding is confirmed. |
| K-012 | CONFIRMED | `claim_kif` remains allowed while the global emergency pause is active because it pays only an already-earned recorded liability. A claim uses only the isolated `KifSolVault`; requires the recorded entitled guardian as runtime signer and pays that same address (D-061 supersedes the older alternate-payout option); cannot exceed the guardian's stored claimable balance; and deducts the same amount exactly once from both that balance and the global KIF claim liability. Overclaim, replay, wrong guardian, wrong destination, wrong vault, liability mismatch, insufficient vault balance, or arithmetic failure rejects atomically. A claim cannot create rewards, change eligibility or history, modify an active distribution, reduce the protected HWM, consume principal, pending contributions, distribution escrow, or operational rent, or access another guardian's allocation. Global pause continues to block every Task 1.3 distribution-economic transition. At the original K-012 decision, handler implementation belonged to separately authorized Phase 2 work; its later accepted implementation and current scoped validation are recorded in the pilot checkpoint. |

## Production architecture decisions

| ID | Status | Decision |
|---|---|---|
| A-001 | CONFIRMED | Production uses only `DepositSolWithSlippage` and `WithdrawStakeWithSlippage`. Initial tolerance is 1 bps; Config may allow 0–1 bps; the immutable program hard cap is 1 bps; a caller cannot weaken the derived floor. A value above 1 bps requires a reviewed program upgrade. Current-pool validation, the stored round floor, exact post-CPI deltas, dynamic technical minimums, and the residual-HWM invariant remain mandatory. Basic unprotected variants are REJECTED. |
| A-002 | CONFIRMED | Validator discovery and every withdrawal leg are permissionless; no whitelist, caller reward, fee reimbursement, or caller custody exists. The official keeper queries Jito's current Preferred Withdraw Validator List API and uses the minimum necessary number of recommended sources. Any on-chain preferred withdraw validator is respected and exhausted under the pinned SPL source-order rules before another validator source. Every candidate must pass current pool/list, checked-record, derived-address, stake-state, source-order, residual, minimum, mint, authority, liquidity, slippage, and HWM checks. API preference is an operational policy, not an on-chain-provable invariant; another caller may choose a different candidate only if all enforceable checks pass. A failed attempt is atomic. Guardians govern policy and pause incidents, not individual validators or legs. |
| A-003 | CONFIRMED | Production custody uses `PendingSolVault`, `PrincipalSolQueue`, `OperationalSolVault`, `DistributionEscrow`, `KifSolVault`, distinct `PrincipalJitoVault` and `PendingJitoVault`, shared decoded token authority `PivAuthority`, and reusable `ActiveDistribution`. Each JitoSOL vault has a different PIV1-derived account-address PDA, is initialized as a 165-byte legacy SPL Token account owned by the legacy Token Program, is bound to official JitoSOL, is controlled by `PivAuthority`, and is not an ATA. Economic categories remain physically and logically separated. |
| A-004 | CONFIRMED | The production lifecycle has six logical boundaries: preparation/snapshot; protected withdrawal plus immediate deactivation; inactive-stake finalization to fixed escrow; atomic beneficiary settlement/accounting; pending-contribution integration; and later principal SOL/Jito compounding deposit. These are not a promise of exactly six transactions: a multi-validator round repeats leg transactions inside boundaries 2 and 3. Unproven later stages remain separate. |
| A-005 | CONFIRMED | One active distribution may use multiple deterministic withdrawal legs. `ActiveDistribution` is a bounded reusable cumulative header; each successful leg uses temporary `WithdrawalLeg` metadata and a Stake Program-owned `WithdrawalStake`, both derived from `(round_sequence, leg_index)`. The target must be assigned exactly using the supplied candidate's maximum safe capacity, with no caller-selected micro amount. Per-leg fee, burn, output, slippage, rent, reward/loss, finalization, and replay state roll into checked cumulative counters. Settlement is forbidden until the exact target is assigned, every successful leg is finalized, and escrow/accounting reconcile. The one-leg public Testnet proof validates an individual leg; multi-leg orchestration remains architecture-confirmed, not live-tested. |

## Governance and authority decisions

| ID | Status | Decision |
|---|---|---|
| G-001 | CONFIRMED | PIV1 remains upgradeable under a 4/6 multisig; guardians are intentionally allowed to modify the full program when necessary. |
| G-002 | CONFIRMED | Squads is the preferred multisig implementation unless Phase 0 finds a concrete incompatibility. |
| G-003 | CONFIRMED | An explicit emergency pause instruction is included despite full upgradeability. |
| G-004 | CONFIRMED | Pause blocks new snapshots, Jito deposits/conversions, delayed withdrawals, finalizations, and migrations. Incoming direct transfers may still arrive and remain pending. |
| G-005 | CONFIRMED | Upgrades and pause may execute immediately after reaching 4/6 approval when the action's existing checks pass. There is no mandatory public timelock. |
| G-006 | CONFIRMED | Temporary mainnet recipient treasuries are allowed before HTFP Vault and Team Owner Pool exist. They must be real controlled addresses, not null/empty addresses. |
| G-007 | CONFIRMED | Recipient addresses can later be replaced under 4/6 authority. |
| G-008 | CONFIRMED | Mainnet program upgrade authority must ultimately be held by the 4/6 Squads multisig, not a single hot wallet. |
| G-009 | CONFIRMED | The deployment goal is for each of the six guardian keys to hold Squads Initiate, Vote and Execute permissions for legitimate PIV1 actions. Execution still requires the existing four approvals, canonical Squads Vault 0 and the action's authorization checks. D-116 records the goal; deployed permissions are established by the applicable observation. |

## Development and launch decisions

| ID | Status | Decision |
|---|---|---|
| D-001 | CONFIRMED | Development is performed with Codex on a Linux VPS. |
| D-002 | CONFIRMED | Mainnet keys, guardian seed phrases, and final deployment signing secrets must not be stored in the repository or given to Codex. |
| D-003 | CONFIRMED | Rust + Anchor is the default stack unless a documented technical reason requires native Solana Rust for a specific layer. |
| D-004 | CONFIRMED | Tests include Rust unit/property tests and TypeScript integration tests. |
| D-005 | CONFIRMED | Local testing uses a controllable mock stake pool/Jito adapter before real cluster integration. |
| D-006 | CONFIRMED | Integration then moves to Solana Testnet using the current officially supported Jito Testnet deployment. Devnet is rejected for the Jito integration unless future official support and current on-chain state are reverified. |
| D-007 | CONFIRMED | Mainnet comes only after local and Testnet validation, adversarial review, verified/reproducible build work, recipient verification, and explicit founder approval. |
| D-008 | CONFIRMED | Initial mainnet capital is expected to be approximately 1-2 SOL, but this is not an on-chain cap. |
| D-009 | CONFIRMED | Code is published by public launch/mainnet launch and must support independent build verification. |
| D-010 | CONFIRMED | AI and community reviews are used, but the project must not claim an independent professional audit unless one actually occurs. |
| D-011 | CONFIRMED | CLI comes before the public dashboard. |
| D-012 | CONFIRMED | A public dashboard is planned, potentially as part of the later HTFP website. |
| D-013 | CONFIRMED | The founder reviewed and accepted the Phase 0 report, the corrected dual-token-vault topology, and scalable multi-validator V1 architecture. Task 0.5 is complete and Phase 1 entry criteria are satisfied for the separately bounded Task 1.1 scaffold. At the time of Phase 0 acceptance, Task 1.1 had not started. |
| D-014 | CONFIRMED | The founder accepted Task 1.1 implementation commit 1d436570570fc31310e3e5d2c1d4d5e92320c65b. Task 1.1 is complete. Task 1.2 has not started; the exact next task is the pure math crate and requires separate authorization and a dedicated branch. |
| D-015 | CONFIRMED | The founder separately authorized Task 1.2 only on the dedicated `task/1.2-pure-math-crate` branch from accepted baseline e6d04530ccfa65ca3a204fcfcb15d37033317654. Its implementation is pending founder acceptance. Task 1.3 and Task 1.4 have not started; the exact next action is founder review of Task 1.2. |
| D-016 | CONFIRMED | The founder accepted Task 1.2 implementation commit 43a3b7497653ff7a246a1e5cf9b760086dd33fcd after independent review found no correction required. Task 1.2 is complete. Task 1.3 and Task 1.4 have not started; the exact next task is Task 1.3, the state and transition model, which requires separate founder authorization and a dedicated branch. |
| D-017 | CONFIRMED | The founder separately authorized Task 1.3 only on the dedicated `task/1.3-state-transition-model` branch from accepted baseline `055c93eebd8cde2d2efac593a8d1f0aaacc949d4`. The bounded state and pure transition model is implemented and pending founder acceptance. Task 1.4 has not started; the exact next action is founder review of Task 1.3. |
| D-018 | CONFIRMED | The founder accepted the complete corrected Task 1.3 implementation: initial commit `33978cf3eda918e4c438b80ed0e12a47b8347519`, final accepted tip `527e381661fe0cfc27e07ad9b44e1601a638ae75`. The four review areas are resolved: prior-cycle yield carry enters the checked historical-value basis before the protected-HWM comparison; settlement derives capped HTFP/Team/KIF amounts with weights `5,900 / 1,950 / 200` over `8,050` and protects residual dust exactly once (`1,800` net gives `1,319 / 436 / 44` and `1` dust); pause gates every Task 1.3 distribution-economic transition through settlement and pending integration/completion; and valid technical insufficiency requires a complete checked positive-shortfall proof. The five serialized layouts and planned spaces are unchanged. Future external-account/handler validation remains deferred, and future `claim_kif` pause behavior remains OPEN. Task 1.4 has not started; its randomized/property and adversarial invariant testing requires separate founder authorization and a dedicated branch. |
| D-019 | CONFIRMED | The founder separately authorized only Task 1.4 on `task/1.4-property-invariant-tests` from accepted `main` baseline `8a512656fc78eff17d2473e6fc37a08e4b77db4d`. Reproducible deterministic property, adversarial model-state, and serialization/layout tests are implemented without a new dependency or account-layout change and are pending founder acceptance. No production correction was required. The future `claim_kif` pause policy remains OPEN. The exact next action is founder architecture review; Phase 2 has not started and requires separate authorization. |
| D-020 | CONFIRMED | The founder accepted Task 1.4 implementation commit `06c39429f3237f6974e21217670c3f0d30b0a571` and the complete Phase 1 specification-as-code foundation. The accepted evidence uses independent deterministic math and state-machine oracles, boundary corpora, coverage guards, rejection atomicity, and all five serialized schemas; it required no production correction, account-layout change, or dependency. This pure-state/property evidence does not replace later handler, CPI, localnet, external-account, Testnet, or Mainnet validation. K-012 resolves claims during pause, while the zero-sized `ClaimKif` marker remains unimplemented. Phase 2 has not started and requires separate founder authorization; the exact next action is scoping and authorization of its first bounded mock/localnet task. This AI-assisted review is not a professional independent audit. |
| D-021 | CONFIRMED | The founder separately authorized only Task 2.1, the narrow deterministic stake-pool interface and fixed-capacity host-only mock, on `task/2.1-mock-stake-pool-adapter` from accepted `main` baseline `7626c0bc0e46ab7437162be7939e01c1c6eff619`. Task 2.1 is implemented and pending founder acceptance. It adds no handler, account context, CPI, local validator, live address, Program ID, deployment, or fund movement and does not claim exact SPL/Jito behavior; real pinned SPL Stake Pool 2.0.3 mapping remains Phase 3 work. Phase 2 is in progress. Task 2.2 and later Phase 2 tasks have not started; the exact next action is founder review of Task 2.1. |
| D-022 | CONFIRMED | The founder accepted the complete corrected Task 2.1 implementation: initial commit `33b1e539f969432f82635d1ca76c59d89f0ec233` and final corrected tip `cb90d468eff4dce60552ba15b2b267b364a47827`. The accepted result covers the synchronous statically dispatched seven-method `StakePoolAdapter`, checked bounded value/error types, informational quotes separated from independently derived executions, exact snapshot-identity equality, the immutable one-basis-point maximum slippage, maximum-safe per-source withdrawal intent, dynamic technical minimum, delayed lifecycle states, explicit reward/loss/stake-rent/metadata-rent categories, replay protection, rejection atomicity, the fixed-capacity host-only `MockStakePool`, deterministic fixed/randomized tests, unique internal zero fee `0/1`, rejection of every other zero-numerator fraction, and future translation of validated external SPL zero-fee encoding to `FeeFraction::ZERO`. The mock is not exact production SPL Stake Pool 2.0.3/Jito behavior and is not exported by the production library; no handler, account context, CPI, Program ID, local validator, RPC operation, deployment, or fund movement exists. `PoolSnapshotIdentity.revision` remains deterministic mock state, while its collision-safe account-derived production representation and all exact real-protocol mappings remain Phase-3-provisional. Phase 2 remains in progress; Task 2.2 and later tasks are not started. The exact next action is separate founder authorization of Task 2.2. This AI-assisted review is not a professional independent audit. |
| D-023 | CONFIRMED | The founder separately authorized only Task 2.2, deterministic contribution intake and pending-queue accounting, from accepted baseline `a4cf7cdcabee7965e81525894627e8f5fc138e03`. Task 2.2 is implemented and pending founder acceptance. Its boundary is pure observation-based accounting for explicit SOL/JitoSOL contributions and idempotent unexplained-balance reconciliation in the two dedicated pending vaults, plus a fixed-size host-only custody mock and deterministic tests. It adds no serialized field, handler, transfer, CPI, Program ID, account derivation, live custody behavior, pending integration, HWM update, or fund movement. Explicit-deposit handler callability during pause remains PROVISIONAL; safe accounting of already-received incoming value remains recordable. Liability-aware reconciliation of principal, operational, distribution-escrow, and KIF custody is still deferred; PROVISIONAL Task 2.3 is the recommended later bounded task, but it is not authorized or started. The exact next action is founder review of Task 2.2. |
| D-024 | CONFIRMED | The founder accepted Task 2.2 implementation commit `e3233b96b533a620e8037d5231baede10877217f` within its documented pure-accounting and host-mock scope. The acceptance covers pure explicit SOL/JitoSOL contribution accounting, dedicated pending-vault reconciliation, checked arithmetic and custody-deficit rejection, idempotence, atomic updates, active-distribution and non-pending-accounting preservation, and the recorded deterministic test evidence. Observations still require future fixed-account and transfer validation; explicit-transfer handler callability during pause remains PROVISIONAL; no real custody, handler, CPI, or localnet behavior is proven; and all-vault normalization remains deferred. Future composition tests must cover pending SOL moved into distribution escrow, distinguish remaining physical pending custody from contribution value awaiting HWM integration, and prevent both double counting and false custody deficits. This acceptance selects no new accounting policy for those deferred cases. Phase 2 remains in progress; Task 2.3 and later tasks are not started. The exact next action is separate scoping and authorization of Task 2.3. |
| D-025 | CONFIRMED | The founder separately authorized bounded Task 2.3 from accepted baseline `66193769d1cbc59cd8630df295b9a784b9c64642` on `task/2.3-vault-reconciliation-model`. It is IMPLEMENTED / PENDING FOUNDER ACCEPTANCE for pure custody derivations and atomic host composition of Task 1.3/2.2 accounting with the Task 2.1 mock. Recognized pending SOL retains full contribution value until HWM integration; only a valid committed active round supplies the physical pending-SOL offset. Proven economic-vault excess is normalized into dedicated pending custody once, preserving historical assets, active obligations, earned KIF liabilities/carry and rent. This implements the already-confirmed contribution treatment, not a new economic destination. Operational surplus derivation remains unsupported without an authenticated funding baseline; real account/transfer validation, exact SPL/Jito mapping, handlers, CPI and localnet remain deferred. Serialized fields, math, dependencies and toolchain pins are unchanged. Task 2.4 and later work are NOT STARTED. The next action is founder review of the committed branch, not publication, acceptance integration or later work. This AI-assisted engineering is not a professional independent audit. |

## Activated technical coordination workflow

### D-026 — CONFIRMED — Technical pilot through founder Testnet testing

Activated in the connected Codex session on **2026-09-08 UTC**; the supplied
mandate itself is labelled **2026-09-09**. Its activation is the founder's
explicit instruction to apply it, not its preparation date. The complete text
is preserved in [PIV1_TECHNICAL_PILOT_MANDATE.md](PIV1_TECHNICAL_PILOT_MANDATE.md).

The pilot may coordinate successive bounded PIV1 implementation, corrective,
review, pinned-dependency, local-testing and normal-commit tasks toward founder
Testnet testing without renewed routine technical approval. This replaces the
earlier review-only scope and per-task fresh-permission/stop workflow; D-025
and older authorizations remain historical records of their original scope.
One writer and separate actual review must produce inspected evidence and an
updated [pilot checkpoint](PIV1_PILOT_STATE.md) for every completed task.

Reviewed development progresses on `integration/piv1-testnet`; technical status
may be `TECHNICALLY VALIDATED / PENDING FOUNDER ACCEPTANCE`, never inferred
founder acceptance. `main` stays at its actual founder-accepted state. Normal
publication of clean reviewed PIV1 development branches to the existing remote
is authorized after targeted secret/generated-file and hook/CI checks. No
force push, history rewrite, automatic release/tag or unrelated publication.

Confirmed economics, governance and custody powers are unchanged. The founder
retains material economic/security decisions and final acceptance. No Mainnet,
real-value movement, unrelated secrets access, new key creation or signing is
authorized. Before any new public-Testnet deployment or fund-moving lifecycle,
prepare the mandate's exact cluster/identity/artifact/budget/operation approval
card and obtain explicit approval. Authority transfers need separate approval.
Tool access is not authority to expand these boundaries.

### D-027 — CONFIRMED — Acceptance of the Tasks 2.3–2.19 foundation milestone

On **2026-09-14 UTC**, the founder explicitly stated (English translation):

> I accept the 2.3–2.19 milestone at commit d9f3371 and authorize its integration into main.

The accepted commit is `d9f3371be6ecb586675e3b38edcc57bd6e9519f8` on
`integration/piv1-testnet`. Tasks 2.3–2.19 are **COMPLETE / FOUNDER-ACCEPTED**
within the bounded scopes recorded in the
[integration review](PIV1_INTEGRATION_REVIEW_2_3_TO_2_19.md) and individual task
reports, including T23-R1. This explicitly supersedes their pending-acceptance
status and the recap request's no-main-integration restriction. Earlier task
reports and the prepared PR body remain historical evidence; no PR was created.

The authorization covers normal fast-forward integration into `main` from
`66193769d1cbc59cd8630df295b9a784b9c64642` of the accepted milestone plus necessary
reviewed acceptance-record documentation. It permits no unrelated source work,
force push or history rewrite. Root completed the normal main fast-forward on
2026-09-14 and independently verified remote main/integration at the accepted
commit; the Task 2.3 branch
remained unchanged. Necessary acceptance records are maintained in separately
reviewed documentation commits. The pilot checkpoint and Git record the current
publication identity.

Acceptance retains **416 host tests +1 doctest/eight gates** on the verified
unchanged source and the separate **historical Task 2.14 artifact's 24 local
SBF tests/70 cases**. No new test run or current-source SBF proof is claimed.
The accepted foundation does not establish a complete PIV1 lifecycle or Testnet
readiness. Actual genesis/protocol composition, prefunding-safe creation,
initializer transport, production protocol/governance/activity handlers and
refreshed runtime evidence remain deferred. Task 2.20 has not started.

No economics, custody powers, governance threshold or live-operation scope
changes. D-026 continues to govern bounded technical progression. Mainnet,
deployment, funds, keys/signing and authority transfers retain their existing
separate approval gates. AI-assisted review is not a professional independent audit.

### D-028 — CONFIRMED — Conditional main integration of Tasks 2.20–2.23

On **2026-09-19 UTC**, the founder instructed (English translation):

> If everything is good, publish to main on GitHub please.

This authorizes normal fast-forward integration from
`5a067ad34d2f2ab0a27f2c6bff312a8b1f772d24` of the reviewed Tasks 2.20–2.23
implementation at `3282e1ebabcb0cd88491d48a391565b8b100afa7`, plus its necessary
reviewed authorization-record documentation. It applies the mandate's existing
exception: "unless a newer explicit founder instruction authorizes integration."
Status is **TECHNICALLY VALIDATED / FOUNDER-AUTHORIZED MAIN INTEGRATION**;
no broader unconditional founder acceptance is inferred.

Root verified the four-commit ancestry, all 94 source/manifest inputs and 20
retained logs. Separate source review and publication safety checks passed.
The prior 448 host tests +1 doctest/eight gates and nine Node tests/eight transport
cases are retained evidence, **not rerun for this documentation-only publication**.
Final documentation review precedes the normal main/integration publication;
Git and the [checkpoint](PIV1_PILOT_STATE.md) record its identity and evidence.
No history rewrite, unrelated work, new economics, Testnet readiness, deployment,
fund movement, keys/signing or authority transfer is authorized. D-026's sensitive-
action gates remain unchanged. Task 2.24 is NOT STARTED; STOP after publication.

### D-029 — CONFIRMED — Conditional main integration after Task 2.32 validation

On **2026-09-26 UTC**, the founder resumed technical work and instructed
(English translation):

> Let's move forward, and if everything works well, commit to main please.

This authorizes normal fast-forward integration of the reviewed development
sequence after the bounded Task 2.32 validation and separate review pass. The
verified starting integration is `60193d63b64f42211f98d9b4910dfc047ab876df`
(Tasks 2.24–2.31); main is `7b74be4b13c019b96a0c8abcbebfbcc361d31089`.
Task 2.32 targets keyless local full-genesis initialization using the three
Task 2.31 validation artifacts. Root must verify the complete intervening diff,
applicable actual/retained evidence, final source review, publication safety and
unchanged protected refs before publication. Git and the pilot checkpoint will
record the exact resulting implementation and publication identity.

Task 2.32 subsequently passed 13 runtime cases and 13 runner regressions. Root
and separate review independently checked 2040 complete account records against
the exact unchanged Task 2.31 artifacts. The first build and first runtime failed
on two test-harness assumptions; reviewed test-only corrections preserved the
independent oracles, and both failed attempts remain recorded. Final source,
binary and runtime-evidence review passed. Cumulative Tasks 2.24–2.31 source and
source-bound retained evidence were also reviewed; earlier suites were not rerun.
The reviewed sequence is **TECHNICALLY VALIDATED / FOUNDER-AUTHORIZED MAIN
INTEGRATION** within its documented scopes. Final documentation and publication
checks passed; root publishes main and integration by normal fast-forward.
Git records the exact commit; the checkpoint retains evidence paths and limits.

This is **conditional main integration authority**, not unconditional founder
acceptance, complete Testnet readiness or new economic/governance authority.
The condition does not permit relabelling failed initialization as success,
weakening tests, hiding unresolved defects or publishing an unvalidated current
task to main. Technical development and compatible corrections continue under
D-026; if the condition is unmet, preserve reviewed progress and explain it.
No force push, history rewrite, automatic release/tag, new live operation,
Mainnet action, deployment, fund movement, secrets access, keys/signing or
upgrade-authority transfer is authorized. All sensitive-action gates remain.

### D-030 — CONFIRMED — Converge on a complete founder-testable Testnet lifecycle

On **2026-09-28 UTC**, after Task 2.38 publication at
`8eee7cb884f2e37bb2a31c48aed77557cf4fb62d`, the founder issued the
**PIV1 — Testnet convergence directive** in the connected pilot session.
This is a confirmed execution-priority decision under D-026. It does not change
accepted economics, governance, custody powers, founder acceptance or main/live
publication authority. Task 2.38 remains technically validated within its recorded
scope; no new founder acceptance of that implementation is inferred.

The priority is the first **complete founder-testable PIV1 economic lifecycle on
Solana Testnet**, using production instruction paths. The next milestones are:

1. Expose and validate the real PIV1 initializer through the production
   instruction boundary.
2. Expose the production runtime handlers required for the complete economic
   lifecycle.
3. Implement the real pinned SPL/Jito stake-pool adapter and protected CPI paths.
4. Execute and review a complete local end-to-end lifecycle using the real
   production instruction paths.
5. Prepare the exact Testnet deployment artifact, addresses, authorities,
   funding requirements and founder test workflow.
6. Stop before the first live Testnet deployment and request the founder's
   explicit deployment authorization with a concise checklist.

Follow this order unless a demonstrated dependency requires otherwise. Record
the concrete blocker, evidence and affected milestone before a departure; resume
the ordered path once it is resolved. Do not create validation-only micro-tasks
unless they close a concrete blocker on this Testnet critical path. Existing
harnesses and source-bound evidence should be reused where applicable. Retained
limitations are not automatically separate prerequisite tasks, and no guard or
required validation is waived to accelerate progress.

For each milestone, use bounded implementation work, separate review, fixes for
demonstrated defects, proportionate targeted tests plus final gates, and reviewed
integration checkpoints. Preserve `main` unless separately authorized. Technical
validation remains distinct from founder acceptance. Keep progress durable before
continuing or interruption; avoid repetitive suites or expanding isolated proof
work without a direct milestone dependency. This replaces the earlier proposed
next isolated Bank failure task and automatic per-task stop scheduling. Historical
reports keep their actual scope, evidence, failures and contemporaneous plans.

Do not reopen accepted economics or ask the founder to choose Rust/Solana
implementation details. Ask only for genuinely missing economic/governance
decisions or sensitive live-operation authorization. Any actual unresolved Task
2.38 defect that blocks this path must be resolved first. Source/result inspection
in this guidance turn found no such unresolved defect: production initializer
dispatch, rather than another synthetic probe, is the next implementation gap.

Before any live deployment or related signing/fund-moving operation, D-026's
existing gate still requires a concrete package: verified cluster/genesis,
exact artifact/hash and public Program ID, required authorities and recipients,
funding source/requirements and bounded fee/rent/test-SOL budget, proposed
operations, stop/recovery conditions and practical founder workflow. Do not invent
addresses, balances or approval. Present the concise checklist and obtain explicit
founder authorization before execution; preparation is not that authorization.
No Mainnet action, real funds, secrets/key creation/signing, deployment, authority
transfer or release/tag is authorized by this directive itself. Retain every
other permanent safety restriction.

The [execution plan](PIV1_CODEX_EXECUTION_PLAN.md) and
[test plan](PIV1_TEST_PLAN.md) contain the actionable milestone/evidence gates;
the [pilot checkpoint](PIV1_PILOT_STATE.md) records current progress and blockers.

### D-031 — CONFIRMED — Publish the validated Tasks 2.33–2.39 sequence to main

On **2026-09-28 UTC**, after Task 2.39/M1 integration publication, the founder
instructed in the connected pilot session (English translation):

> Please publish to main everything that is not there yet but has already been validated.

This explicitly authorizes normal fast-forward main integration of the exact
reviewed implementation tip `bf32d87e06a2d54c8e1c0192faaa7855d246dbc0`, plus
necessary reviewed documentation of this authorization/publication. Starting
main is `4cc4ea11e87c2f1a2f85b9ed48358f2a881821b3`. The eight-commit sequence
covers Tasks 2.33–2.39 and D-030's Testnet convergence guidance. These tasks are
**TECHNICALLY VALIDATED / FOUNDER-AUTHORIZED MAIN INTEGRATION** within their
recorded scopes; no unvalidated future task belongs to this authorization.

Root verifies the intervening diff, retained source-bound evidence, independent
review and publication safety before publishing main/integration normally, then
checks the actual resulting refs. This documentation-only publication turn does
not rerun tests/builds or start M2. Existing task reports retain their actual
executions, failed attempts, limited evidence and contemporaneous status. Git,
the publication receipt and [pilot checkpoint](PIV1_PILOT_STATE.md) record the
final identity and checks without inventing a future commit hash.

This is explicit main integration authority, **not broader founder acceptance**,
complete Testnet readiness or a change to accepted economics/governance. D-030
still places M2 next after M1's bounded completion. No force push, history rewrite,
automatic release/tag, secrets/key creation/signing, deployment, fund movement,
Mainnet operation or authority transfer is authorized. D-026's exact live-Testnet
approval gate and every other sensitive-action restriction remain unchanged.

### D-032 — CONFIRMED — Block explicit contributions during emergency pause

On **2026-09-28 UTC**, during Task 2.40/M2, the founder answered the outstanding
D-023/D-024 contribution-handler policy question (English translation):

> Block explicit deposits during the pause (recommended).

Production `deposit_sol` and `deposit_jitosol` must reject while Config is paused,
before any transfer or contribution-state effect. The question explicitly retained
accounting of direct incoming transfers already received in either option; this
remains required during pause. Reconciliation does not authorize staking,
integration, distribution or other paused economic operations. This resolves only
explicit contribution callability previously marked PROVISIONAL; it does not
change the accepted contribution/HWM accounting or the isolated K-012 claim rule.
No deployment, main publication or broader acceptance is authorized by this choice.

### D-033 — CONFIRMED — Publish the validated Tasks 2.40–2.46 sequence to main

On **2026-10-03 UTC**, after Task 2.46 integration publication, the founder
instructed in the connected pilot session (English translation):

> Please publish everything that is validated to main.

This authorizes normal fast-forward main integration from
`8912cfeffcd83fa12cc1a68937a9de8dd5c6b091` through the exact reviewed tip
`7624f93bf55721cb74687677a26c51fcf25cd669`, plus necessary reviewed
authorization/publication documentation. The covered sequence is:

| Task | Reviewed implementation commit |
| --- | --- |
| 2.40 — Guardian heartbeat and authorized pause | `1b1677c7df57925012e4f36ee597423aa641344d` |
| 2.41 — Explicit SOL/JitoSOL contribution intake | `3a5c3ce9179975c2cfd7ba09d379459aaa53a8d0` |
| 2.42 — Economic surplus normalization | `9856ec8de01ca5706296bf59e63f9396bce4ecbf` |
| 2.43 — Initial contribution bootstrap | `c47272acbb2f9628cc308935b1c6b5f1fa575406` |
| 2.44 — Protected principal deposit | `a18f33a2b5e9cd38ea1f6413d3e4e2e7d74a810c` |
| 2.45 — Liquid distribution preparation | `17bc0760390034157a932e51de674f976d114922` |
| 2.46 — Active-source withdrawal preparation | `7624f93bf55721cb74687677a26c51fcf25cd669` |

Status: **TECHNICALLY VALIDATED / FOUNDER-AUTHORIZED MAIN INTEGRATION** within
each task's documented scope. Root verifies actual refs, cumulative ancestry,
retained source-bound validation, separate review and hooks/CI before normal
publication, then independently verifies resulting main/integration refs. This
is a documentation/publication operation; no tests/builds or implementation are
repeated. Git, the publication receipt and pilot checkpoint record the final
identity. Historical reports keep their actual findings, corrections and limits.

This authorization does not cover unvalidated future work, broader founder
acceptance, complete Testnet readiness or an economic/governance change. M2/full
M3–M6 remain open under D-030. No force push, history rewrite, release/tag, secrets,
key creation/signing, deployment, fund movement or authority transfer is inferred.
The exact live-Testnet approval gate remains unchanged. Future technical work
uses reviewed integration checkpoints under D-026 until separately authorized
for main publication.

### D-034 — CONFIRMED — Stop after technically validated M4; M5 requires explicit authorization

On **2026-10-12 UTC**, the founder instructed in the connected pilot session:

> When M4 is fully completed and technically validated, stop before starting M5 and notify me with a concise completion report.
>
> Do not start M5 until I explicitly authorize it.

This adds a mandatory milestone boundary to D-026/D-030: finish and technically
validate M4, retain its separately reviewed completion checkpoint, then stop and
report the completed scope, actual validation evidence and remaining limitations
briefly in French. Do not begin M5 package preparation until explicit founder
authorization to start M5 is recorded. Generic continuation or full technical
access is not that authorization. The separate live-deployment authorization gate
still applies after any future M5 authorization.

M4 is currently incomplete and blocked under Task 2.51; this directive is not a
completion claim or an immediate stop of authorized M4 work. Accepted economics,
founder acceptance and main-publication limits are unchanged. Historical D-030
instructions to continue through the ordered milestones are subject to this new
stop boundary.

Later D-039 narrowly authorizes M5 preparation with the incomplete M4 reservation;
the original instruction above remains its historical decision record.

### D-035 — CONFIRMED — Publish reviewed validated work to main after bounded continuation

On **2026-10-12 UTC**, the founder explicitly instructed the pilot to continue
and then publish all technically validated work missing from main. Actual takeover
was clean integration `c481433b9de498384aba299fda445116cbb19396`, main
`1054ff3751ca4169eab7e46d77452634b11fc695`, protected Task 2.3 `3677fee`.

This authorizes normal fast-forward main publication of the separately reviewed
validated implementation sequence currently missing from main, plus the bounded
Task 2.51 continuation only to the extent its correction is technically validated,
and necessary reviewed authorization/checkpoint records. Root must verify exact
ancestry, final source-bound evidence, separate review, hooks/CI and actual remote
refs. The final publication receipt and Git identify the included commits.

A work-in-progress lifecycle report does not declare the lifecycle complete.
Existing task-level host/static/runtime scopes and unresolved blockers remain
explicit; an independently validated correction may be published without claiming
full M3/M4 completion. Do not publish an unreviewed or unvalidated new correction.
This is main-integration authority, not broader founder acceptance, changed
economics, live operations or permission to start M5. D-034's mandatory stop after
fully technically validated M4 remains binding. No force push, history rewrite,
release/tag, signing, secrets, deployment, funds or authority transfer is inferred.
Future work outside this bounded publication returns to reviewed integration
checkpoints unless separately authorized.

The bounded continuation closes the first complete positive local lifecycle
with reviewed fixture compatibility and settlement allocation corrections: 595
host tests +1 doctest/eight gates, strict SBF and Bank I pass. Full M4 remains
incomplete for its documented adverse runtime coverage. Preserve all prior failed
attempts and source/artifact-specific limits; main publication changes none of them.

### D-036 — CONFIRMED — Publish the reviewed continuation through runtime V to main

On **2026-10-16 UTC**, the founder explicitly requested publication of completed
work to GitHub `main`. This authorizes normal fast-forward publication of the nine
reviewed integration commits after `2f8d08368742b7a6c48a8f4e00096be217138fe9`
through `07133aa5fe18f0879843b5d2bf2ed184aa7608aa`, plus the necessary reviewed
D-036 authorization/checkpoint documentation. Root verifies ancestry, retained
source-bound validation and separate review, hooks/CI, and actual remote refs.
Git and `/tmp/piv1-main-publication-20261016-a/publication.json` identify the final
published main/integration commit. Protected Task 2.3 remains `3677fee`.

This supersedes earlier integration-only/main `2f8d083` publication statements
only for the covered sequence; historical runtime results, failed attempts and
limitations remain unchanged. No tests, builds or runtime are rerun for this
documentation/publication operation. Technical validation and main publication
do not establish founder acceptance or M4 completion. D-034 still requires the
reviewed M4 completion report and STOP before M5, which remains unauthorized.
The separately platform-blocked internal-failure case remains stopped/unwaived.
No economic change, force push, history rewrite, release/tag, secrets, signing,
key creation, deployment, funds or authority transfer is authorized. Subsequent
work returns to reviewed integration checkpoints unless separately authorized
for main publication.

### D-037 — CONFIRMED — Revisit suspended local M4 work under normal platform controls

On **2026-10-18 UTC**, after discussing the historical Daybreak/Astra interruption,
the founder explicitly authorized revisiting and continuing the suspended work
in the connected chat, then reiterated the request to advance. The original
messages are retained in the session and the resumption-authority evidence.
This permits reassessing and normally resuming the local M4 regression within
D-026, superseding the repository's automatic-resumption prohibition for that
attempt. It does not authorize disabling or bypassing platform controls, changing
accepted economics, waiving evidence, declaring acceptance, publishing to main,
starting M5 or performing a live operation. D-034 remains binding.

Normal delegation/design review began, but the writer then received a fresh
platform rejection before any test, build or runtime execution. Root stopped
without rephrasing, retrying, changing model or routing execution elsewhere.
Partial edits were preserved with hashes and restored out of the working tree;
no failed or incomplete implementation is published as validated. The renewed
interruption is recorded in the pilot checkpoint and
`/tmp/piv1-m4-internal-resume-20261018-a/interruption.json`.
This decision is owner authorization, not evidence of platform access clearance.
M4 remains incomplete; its outstanding criterion is unwaived and M5 unauthorized.

### D-038 — CONFIRMED — Publish reviewed integration checkpoints to main

**D-038 — Founder-authorized main publication (2026-10-18 UTC).**
The founder requested updating GitHub and publishing all already validated work
on main. This authorizes normal fast-forward publication of the 14 reviewed
integration commits after `705e1518e7de17e31d3e5ef2c6c92d4a89683166` through
`4adedfd266f96288fc898501a8e49dbcadc2a032`, plus this reviewed publication checkpoint.
The scoped acceptance proposal remains a proposal, not an accepted decision.
M4 remains technically incomplete; its internal-callee-failure evidence gap is
unwaived and the rejected operation remains stopped. M5 is not authorized.
No new test, build or runtime result is claimed; retained reviewed evidence binds
the unchanged implementations. No deployment, secrets, signing, authority transfer,
release/tag or history rewrite is included. Protected Task 2.3 remains `3677fee`.
Git and `/tmp/piv1-main-publication-20261018-a/publication.json` record the actual
publication result and identity. Earlier main/integration-only statements describe
historical scope; this authorization supersedes them only for this bounded sequence.
Subsequent work returns to reviewed integration checkpoints unless separately
authorized for main. Publication does not establish founder acceptance or M4 closure.

### D-039 — CONFIRMED — M5 preparation with an explicit M4 reservation

On **2026-10-18 UTC**, the founder sent
`PIV1_M5_REPRISE_GPT_6_1_SOL_2026-10-18.md` to the existing pilot. Its exact copy
is retained as `/tmp/piv1-m5-readiness-20261018-a/founder-directive.md`
(SHA-256 `359c3dece304be7296b70ac35adfeae72ca109f66da3d3a1f76eef8f883c1d45`).

The founder explicitly authorizes **M5 PREPARATION** while M4 remains
**TECHNICALLY INCOMPLETE / ONE RECORDED EVIDENCE CRITERION OPEN**. This is a
narrow change to D-034's sequencing/authorization rule, not M4 completion,
acceptance of the validation-scope proposal, removal of the internal-callee-failure
criterion or a claim that source reasoning replaces runtime evidence. Carry that
reservation into separate readiness review before any live approval. The
platform-rejected operation and interrupted drafts remain stopped; do not retry,
rephrase, reroute or execute them, including through a model change.

Permitted work includes a finite actual-Testnet readiness matrix, official public
documentation and narrowly scoped read-only RPC after cluster/genesis checks;
offline transaction/governance assembly and bounded compatible technical work with
separate review; and an exact founder testing package. Preserve accepted economics,
custody, schemas, pinned production dependencies/toolchain and evidence. No new
economic policy or validation-scope waiver is implicit. Missing public identities
remain OPEN, without invented addresses or private-key access. Use the single
[M5 readiness register](PIV1_M5_TESTNET_READINESS.md) and existing canonical files.

Use economical bounded work and a separate reviewer. Use GPT-6.1 Sol/High for
routine pilot work; Extra High is limited to bounded critical transaction,
authority, code or final-readiness reviews. No silent Astra fallback or Max/Ultra.
Verify observable custom-agent overrides and report only observed settings;
do not rewrite global configuration. Standard speed is requested, but its actual
setting is not exposed and must not be reported as verified. Reuse source-bound validation; run
new checks for changed behavior or demonstrated defects, not because the model
changed. The [initial register](PIV1_M5_TESTNET_READINESS.md) records new read-only
observations, no new tests/builds/runtime and a public package that is NOT READY.

Normal reviewed publication to `integration/piv1-testnet` remains authorized under
the mandate. D-038 covered its exact past main sequence; new main publication is
not authorized. Live Testnet deployment remains **NOT AUTHORIZED** and Mainnet is
out of scope. No signing, wallet/key operations, on-chain account/lookup-table/
proposal creation, transaction submission, airdrops, funds movement, authority
transfer, release/tag or history rewrite is authorized. A future live decision
requires a reviewed exact package, disclosed residual risks and separate explicit
founder authorization; never deploy automatically.

### D-040 — CONFIRMED — Publication of reviewed M5 preparation to main

On **2026-10-19 Europe/Warsaw**, the founder requested: “publie tout ce qui est ok
sur main stp”. This authorizes normal fast-forward publication of the ten already
reviewed integration commits after main `a524cc616624f41aa54141b3ac0838edd6c0f48b`
through `78ab8a4c7ea16ffde5a4fd632466cdd6ebfd84c7`, plus this separately reviewed
publication/authorization checkpoint. The bounded sequence is `21cd68e`,
`ffe054d`, `3c3589d`, `a0f785b`, `9418d9c`, `b4827e0`, `454fc59`, `7216a6b`,
`5a76a06`, `78ab8a4`. Exact full identities, parents, trees and retained review/
publication hashes are recorded in
`/tmp/piv1-main-publication-20261019-a/history-audit.json`.

The scope includes reviewed M5 readiness/compatibility evidence, validation tools
and offline client plans, within their documented limits. Publication is not
founder economic acceptance, M4 completion, a criterion waiver, public readiness or
live deployment approval. M4 remains technically incomplete; its stopped operation
and drafts are untouched/unwaived. D-039 continues to authorize M5 PREPARATION
only; the public package remains NOT READY and deployment NOT AUTHORIZED.

Existing ten commits are integrated unchanged. Only six canonical authorization/
checkpoint documents are newly edited in this publication turn. No application
suite, build, Solana runtime or RPC is rerun; reviewed historical results remain
retained evidence. No production/economic/dependency/toolchain/artifact change,
secrets, signing, funds movement, authority transfer, release/tag or history rewrite
is authorized or performed. Protected Task 2.3 remains `3677fee`. Root verifies
actual resulting main/integration refs; Git and
`/tmp/piv1-main-publication-20261019-a/publication.json` record completion/identity.
Later work returns to reviewed integration-only publication until separately
authorized for main. Earlier restrictions are superseded only for this sequence.

### D-041 — CONFIRMED — Seven Testnet identities and bounded wallet funding

On **2026-10-19 Europe/Warsaw**, the founder explicitly approved seven new
Testnet-only keys (six disposable guardian candidates plus a separate payer) and
funding up to **1 SOL per new address**, total at most **7 SOL plus network fee**,
from public source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`.
The trusted session scope is retained in
`/tmp/piv1-testnet-identity-funding-20261019-a/authorization.json`.
Root generated those keys privately once and finalized the single reviewed
seven-destination System funding transaction; [the register](PIV1_M5_TESTNET_READINESS.md#current-authorized-testnet-identities-and-wallet-funding--d-041)
and [public setup record](PIV1_TESTNET_IDENTITY_SETUP.json) identify execution.

This supersedes prior no-key/no-signing/no-funding statements **only for these
seven identities and this capped Testnet funding**. It is a one-shot initial
budget, now consumed by one finalized transfer: no refill, standing authority over
the source balance, regeneration or overwrite. The accepted six-guardian/4-of-6
requirement remains unchanged. It authorizes no exact new Squads creation or
configuration profile/transaction, including proposed timelock0/rentCollectorNone,
PIV program key/deployment, authority
transfer, Mainnet operation, new economics or new main publication. Further
Squads creation requires an exact reviewed packet/current fees/funding and separate
explicit authorization. Remaining slots, vault indices, pause and KIF anchor stay
OPEN. D-039's M4 incomplete/open/unwaived reservation and stopped-operation limits
remain binding; public package NOT READY and deployment NOT AUTHORIZED.

### D-042 — CONFIRMED — One exact Testnet Squads creation, subject to its debit cap

On **2026-10-19 Europe/Warsaw**, the founder replied **“oui j'autorise”** to
root's exact reviewed creation card at integration `ca9bc19`: create candidate
`9mwto7RNokYc8n8MPtzHpubwwnKcborY2r9RnfZAScVS` with the six existing guardian
members, threshold 4, permission mask 7, autonomous config authority, zero timelock,
no rent collector/memo. Existing payer/creator is
`H2AaoG8HZKfNyZzMhDGMB8n9edviyHtJGKpPL3uYpxt4`; createKey signer is guardian 0.
The unchanged proposal `PIV1_TESTNET_SQUADS_CREATION_PLAN.json` has SHA-256
`6ceb6b796464e53036708bda12e22de9529d8b6459c3c8efec0c9b0649b00bff`.
It describes the approved 219-byte payload/619-byte one-instruction packet;
only fresh blockhash/signatures may change. Total payer debit is at most
**3,000,000 lamports**. Authorization is retained in
`/tmp/piv1-squads-create-execution-20261019-a/authorization.json`.

This permits only that one Testnet creation with the prescribed existing signers,
subject to its budget. It does not authorize additional transfers/refills, new
keys, original-source use, PIV deployment, authority transfer, Mainnet, main
publication, economic change, M4 acceptance/waiver or stopped-operation resumption.
The immutable original proposal's pre-approval flags are historical; this decision
records the later trusted approval without rewriting that signed-off input.

Execution remains **HELD / NOT SUBMITTED**: separate source review establishes
that create_v2 reads a mutable global creation fee at inclusion and carries no
maximum-fee argument. With 1 SOL in the payer, preflight checks do not enforce
the agreed cap atomically. The separate atomic refund-plus-creation proposal in the readiness register is
**NOT AUTHORIZED**; obtain approval for its additional return transfer and changed
transaction envelope before any refund or revised execution. Preserve the existing approval rather
than asking to approve the unchanged multisig profile again. M4 remains open/
unwaived, public package NOT READY and PIV deployment NOT AUTHORIZED.

### D-043 — CONFIRMED — Exact atomic Testnet return and Squads creation

On **2026-10-19 Europe/Warsaw**, after reviewed integration `be4b387`, the founder
replied **“go j'autorise faut qu'on avance”** to root's exact revised card. This
explicitly authorizes **one atomic Testnet transaction** returning **997,663,360
lamports** from existing H2 payer to original source
`4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`, then creating the already approved
4/6 Squads at `9mwto7RNokYc8n8MPtzHpubwwnKcborY2r9RnfZAScVS` in the same packet.
The payee/source never signs or supplies funds. The H2 payer is emptied:
**gross debit 1,000,000,000 lamports**, including the return; expected **net own
cost 2,336,640 lamports** (rent 2,326,640 plus network fee 10,000), capped at
3,000,000 excluding returned funds. Each guardian retains 1 SOL.

This narrowly supersedes D-042's single-instruction envelope/gross-debit basis
and pending additional-transfer gate. The unchanged creation profile, six ordered
roles, two existing signers and 219-byte payload stay approved. The added System
return changes the full legacy packet to 668 bytes/eight static keys/two
instructions; only a fresh blockhash and the two actual signatures may change
that exact reviewed envelope. Reviewed proposal
`PIV1_TESTNET_SQUADS_CAPPED_PAYER_PROPOSAL.json` SHA-256 is
`174af0437fb80b2bad309970c668ea102cf18251bcc5e16cbdbe2ec9b6efea5a`.
Its pre-approval flags are retained historical preparation; this newer direct
human decision supplies approval. Net exposure concerns originally funded funds,
not an immutable gross-fee argument against arbitrary unsolicited extra credits.

Root may privately load only existing payer and guardian-0 keys for this exact
transaction, verify signatures, signed-simulate, submit once and reconcile finalized
state. Fresh genesis/image/Config-zero-fee/rent/fee/balance/absence gates and separate
executor review remain mandatory. Instruction state commits/rolls back atomically;
a failed included transaction can charge its network fee. No refill, repricing,
automatic retry, new keys, guardian/source debit, PIV deployment, Mainnet,
authority transfer, new main publication, economic change, founder PIV acceptance
or M4 waiver. If outcome is uncertain, status reads only. Preserve old disabled
drafts unchanged. Authorization/result/public evidence are retained in
`/tmp/piv1-squads-atomic-execution-20261019-a`. Root subsequently finalized exactly one transaction at slot **454165126**,
fresh reread **454165136**, signature `51BqDxFxy9E8aejSiXEN8miwFr7Nqvs7S32UbzNu2cF9ivbvjWsFEKTnoVhTjP6aXVhekh6z1CbK1VVySLEnwwSn`.
The [public setup record](PIV1_TESTNET_SQUADS_SETUP.json) binds full bytes/state,
source credit, payer zero, exact cost and separate evidence review. This one-shot
authorization is now consumed; no automatic retry/refill or later operation.
Permission and the independently verified execution remain distinct evidence.

### D-044 — CONFIRMED — Reviewed main publication through the offline pause planner

**Current publication — D-044 founder-authorized main integration (2026-10-19 UTC).**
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

### D-045 — CONFIRMED — One disposable Testnet PIV program identity generation

On **2026-10-20 Europe/Warsaw**, after reviewed integration
`9f3459a57bff7793d9aabbf02b2ebcec01bbe47e`, the founder replied
**“je confirme et j'autorise”** to the exact one-key generation card. This
explicitly authorizes one new disposable **Testnet-only PIV program Ed25519 keypair**,
not another guardian, payer or ALT key. Approved proposal JSON SHA-256 is
`8437817b20db803f309afa990a2978f1a0dba7488d367de0a6a1908dce5c3651`;
its original pre-approval flags and guide remain unchanged historical inputs.

Root completed exactly one reviewed helper invocation at **2026-10-20 17:34:29 UTC**,
storing the key outside Git in the proposed exclusive setup directory owned by
jerem (0700), file (0600), without changing existing ancestor permissions.
The public program identity is
`GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux`.
The helper reads only its newly created file once and validates public derivation
without signing; no pre-existing key is read. Public completion and evidence hashes
are in [the setup record](PIV1_TESTNET_PROGRAM_IDENTITY_SETUP.json).

This **one-shot authorization is consumed**: no overwrite, regeneration, automatic
retry, backup/copy or additional key creation. Zero RPC, signing, transactions,
funding, SOL movement, rent and network fees occurred or were authorized.
No PIV deployment, authority transfer, Mainnet, new main publication, economic
change, founder delivery acceptance or M4 waiver is included. Ordinary local JSON
is unencrypted and does not establish independent custody, snapshot protection
or memory-zeroization guarantees. No on-chain account, balance, loader state,
actual-address artifact portability or deployment readiness is proved.

Separate source review precedes execution; separate public-outcome and checkpoint
review follow without rereading or hashing the private file. Pre-execution
metadata-policy, dependency-resolution and root wrapper API corrections are
preserved; none was a failed key-generation attempt. M4 stays open/unwaived and
stopped drafts untouched; M5 preparation only, public package NOT READY and PIV
deployment NOT AUTHORIZED. D-041/D-043 remain consumed; main/protected Task 2.3
are unchanged. Next assemble the exact remaining public artifact/ALT/recipient/
funding/founder package, without silently selecting slots, vault indices, initial
pause, KIF anchor or test amounts.

### D-046 — CONFIRMED — Profile acceptance and three unsigned funding/ALT packets only

On **2026-10-20 Europe/Warsaw**, after reviewed integration
`77968ce582cc389a4bb91cd151cbe7ed4b5b6f68`, the founder replied:
**“ok je valide le profil proposé, prépare les transactions exactes pour le financement et l’ALT, sans rien envoyer ni déployer pour le moment stp”**.
The exact public reply and immutable card hash are bound in
[the unsigned packet record](PIV1_TESTNET_FUNDING_ALT_PACKETS.json).

This accepts the proposed profile: existing six PIV guardians in G0..G5 slot order,
permutation [3,1,4,0,5,2], four distinct G0..G3 approvers, governance/HTFP/Team
vault indices 0/1/2 with their stated recipient purposes, G0 creator/executor/fee
payer/ALT authority and distinct H2 rent payer. Initial pause=true, technical
capacity 1x/894,552 and the fresh-Clock-anchor capture/freeze policy are accepted.
Actual KIF timestamp and artifact deployment selection remain unset. No economic
policy, independent custody, observed authority or successful runtime is inferred.

The founder requests **exact unsigned preparation of only three packets**:
one fixed 4WK→H2 credit 4,700,000,000 lamports with source fee cap 10,000;
ALT create; and exact 16-entry ALT extension with G0 authority/fee payer and H2
rent payer, ALT fee caps 10,000 each. All five signature slots remain zero.
No recipient-funding packet is included. Root may perform bounded official
read-only observations and offline assembly/review; this is not authorization
to access private files, sign, simulate, submit, transfer funds, create/extend ALT,
hand over a buffer, deploy, initialize PIV, unpause or run economic actions.
No main publication or renewal of consumed D-041/D-043/D-045 is granted.

Root prepared the three full unsigned packets once after separate source review;
separate actual-wire and raw-freshness audits pass. Eleven read-only requests/five
HTTP batches include final observations proving the blockhash expired and selected
ALT slot left SlotHashes. All three packets are **ARCHIVED EXPIRED—DO NOT SIGN OR SEND**;
no helper rerun or packet/address rebinding occurred.

The mechanical ALT candidate and blockhash are snapshot-only evidence. Live ALT
selection/state, actual funding and signed execution stay unproved/unset. Preserve
expired packets without automatic refresh/rebinding. Future exact execution needs
its own explicit scope and fresh state/lifetimes; profile acceptance supplies none.
M4 stays technically incomplete/open/unwaived and stopped drafts untouched;
M5 preparation/public NOT READY/deployment NOT AUTHORIZED. Root publishes reviewed
integration only; main/protected references and 2-GiB reserve remain unchanged.

### D-047 — CONFIRMED AND CONSUMED — Fixed funding and one exact Testnet ALT

After reviewed integration `3b3ee0fd88335828e9a9bdfe694f9e9eb0a70257`, the founder
replied **“on avance j'autorise”** to the exact funding/ALT report. This authorizes
only one 4WK→H2 credit 4,700,000,000 lamports (source fee<=10,000), one fresh G0/H2
ALT creation and exact 16 extension (G0 fees<=10,000 each/20,000 total), including
a fresh SlotHashes candidate derived AFTER funding finalizes and frozen BEFORE
phase approval. Only the 32 blockhash bytes may refresh after approval before a
single signature attempt; no old archive is rebound. Root-only existing source/
H2/G0 signing, exact signed simulation and at most one send per phase are included. No recipient, new key,
program key, buffer handover, PIV deployment/initializer/economics or main publication.

Root finalized all three once at 454845162/454845438/454845694, fees 5,000/10,000/
10,000. Actual ALT `4SoVCaX8tzTE1R6jGMJTArPq75afvBtVyr93Mm6hbTFF` holds 3,535,680;
final reread 454845700 verifies G0 authority/exact 16/active/strict later-slot warmup.
H2/source/G0 final balances 4,696,464,320/128,763,968,087/999,980,000 are factual,
not renewed spending authority. The [public result](PIV1_TESTNET_FUNDING_ALT_SETUP.json)
binds all signed bytes/signatures, exact deltas and separate actual phase reviews.
92 RPC/90 HTTP comprise 86 ordinary reads, three signed simulations and three sends;
no retry or failed execution. Canonical Rent/image checks and actual costs pass;
no inclusion-time atomic rent cap is claimed. Public oracle/parser/count premise
corrections are retained, not failed application runs. D-046 expired archives stay exact.

**All D-047 scope is consumed. Never repeat funding, recreate/re-extend, re-sign or
send again.** No further private read/signing/funds/ALT change or future refill is
authorized. Any uncertainty is reconciled read-only with existing signatures.
D-041/D-043/D-045 stay consumed; M4 open/unwaived/stopped drafts untouched.
M5/public NOT READY/PIV deployment NOT AUTHORIZED. Old tests/Bank/SBF are retained,
not rerun; publication is reviewed integration only, main/protected unchanged.
Preserve active evidence and the 2-GiB reserve. Prepare remaining work under the
existing mandate; later sensitive live actions need their own exact scope.

### D-048 — CONFIRMED — Conditional Testnet deployment subject to actual readiness

After reviewed integration `fafdd48d1d6d8d94b901506c33e3bbd5495a7b7d`, the founder
states **“on avance j'autorise le deploiment si tout est pret sinon on avance poour que tout soit pret stp”**.
This records explicit conditional deployment permission and continued preparation.
Preserve that permission for the eventual exact reviewed Testnet package instead
of requesting routine technical approvals again. Its readiness condition is not
currently satisfied: the public package is NOT READY and M4's recorded criterion
remains technically incomplete/open/unwaived. This statement does not waive that
criterion, accept the pending M4 scope proposal, change economics/governance or
renew consumed D-041/D-043/D-045/D-047. It is not authorization to execute expired
packets or prematurely perform partial sensitive operations while readiness is unmet.

Continue local/read-only preparation and separate review of exact artifact, loader,
authorities, funding, recipients, transport and workflow. Before any live action,
record the independently reviewed exact package, its readiness conclusion and
any genuinely missing founder risk/governance decision. No live action follows
from this checkpoint; no Mainnet, main publication, secrets/signing or authority
change is performed. Normal reviewed integration publication remains authorized.
Stopped M4 operations/drafts stay stopped; preserve their evidence and the2GiB reserve.


D-048 preparation outcome (2026-10-20): one guarded host build passes; the first
local Bank run fails after seven setup/governance successes. At the atomic step,
the runtime rejects loader Deploy CPI before native loader invocation. The current
recipe is **INVALID_DIRECT_DEPLOY_CPI_DO_NOT_EXECUTE**; no ELF deployment/canary,
post-failure full map or rollback proof follows. Official reviewed 4.4 CPI source
has the same relevant restriction as local 4.2; loader-branch-only review was
insufficient. Original proposals remain immutable historical evidence. See the
[blocked result](PIV1_TESTNET_ARTIFACT_LOADER_READINESS.json) for raw receipts.
Conditional permission remains recorded, **READINESS UNMET / NO LIVE TRIGGER**.
Prepare a separately reviewed top-level atomic bootstrap/handover alternative only
as UNSELECTED/UNAPPROVED/UNEXECUTED: temporary authority and changed pre-vote
Buffer/four-approval/hash guarantees need exact review, not silent relaxation.
No new governance policy, M4 waiver, live action or consumed-scope renewal occurs.


D-048 technical continuation (2026-10-21 Europe/Warsaw): one offline assembler and
six host wire groups pass for an **UNSELECTED/UNAPPROVED** atomic top-level bootstrap
alternative. Complete final wire is 1,035 bytes/six zero signature slots: three
native zero self-transfers request G1/G2/G3 exact-message endorsements alongside
G0/H2/PIV, then consecutive Program create/Deploy with temporary G0/SetAuthority
to intended final vault0. This is not Squads votes or native membership/hash/threshold
or global alternate-message enforcement; G0 remains Buffer writer until inclusion.
It changes the prior unapproved technical recipe, not confirmed final 4/6 governance,
and does not establish a founder-confirmed first-instruction PDA rule. No exception,
artifact, authority recipe or live action is selected/approved by this host result.
The prior direct loader-CPI recipe stays INVALID_DIRECT_DEPLOY_CPI_DO_NOT_EXECUTE;
ELF/runtime compatibility remains unproved. Continue positive validation/exact package
preparation; D-048 remains conditional/readiness unmet/no live trigger, M4 open/unwaived,
stopped drafts untouched and consumed scopes unrenewed. No new decision is made.
See [proposal](PIV1_TESTNET_ATOMIC_BOOTSTRAP_PROPOSAL.json) for exact public bytes/limits.


D-048 technical continuation (2026-10-21 Europe/Warsaw): one isolated guarded host
build/run passes native atomic bootstrap 1,035B/six zero slots and newly deployed
production heartbeat 601B/one zero slot at slot 2. Root/separate audits verify exact
ELF loader acceptance at actual PIV ID, fresh Program/PD/final vault 0, full maps,
one PD-create CPI outer 7/stack 2 and activity-only heartbeat delta. Local fees total
35,000; CU 5,940/59,920 and loaded 895,430/897,649 are bounded local measurements.
Buffer/app state are explicit fixtures and all signatures zero; no upload/initializer/
full lifecycle, actual endorsements/Squads votes or exact Testnet 4.4 replay is proved.
The prior failed direct loader-CPI recipe remains invalid and immutable. This is
technical local success, not selection of the temporary bootstrap trust exception
or artifact, a new founder decision, M4 waiver or live trigger. Prepare the exact
remaining governed initializer/trust/version/resource/funding package under existing
mandate; D-048 permission stays conditional/readiness unmet, M4 open/unwaived and
stopped drafts/consumed scopes untouched. See [bounded runtime](PIV1_TESTNET_ATOMIC_BOOTSTRAP_RUNTIME.json).

D-048 technical continuation (2026-10-21 Europe/Warsaw): a new offline initializer
wrapper validates one supplied existing ALT snapshot and emits only the remaining
Squads buffer/proposal/four approvals/v0 execute. V1 had six passing groups and one
fixture error before the planner call; a test-only correction precedes v2 seven
passing groups plus template/null (48 missing). Root/separate literal audits verify
18 final synthetic packets/38 zero slots, exact 568-byte table, full-u64 slots and
16 target order; no ALT setup, extra reuse-only authority signature or rent re-spend.
Supplied snapshots are unauthenticated and not refreshed; no real Clock anchor,
artifact/bootstrap trust selection, fee/funding sufficiency, actual votes/signatures
or initializer runtime follows. Prior local runtime and invalid direct Deploy-CPI
archives stay unchanged. Continue exact governed package preparation under D-039;
D-048 remains conditional/readiness unmet/no live trigger, M4 open/unwaived and
stopped drafts/consumed scopes untouched. No new founder decision is made.
See [offline existing-ALT initializer](PIV1_TESTNET_EXISTING_ALT_INITIALIZER.json).

D-048 technical continuation (2026-10-21 Europe/Warsaw): final isolated startup
passes 11 local entries/23 zero slots/115,000 local fees: native deployment at the
actual public PIV ID, nine real Squads existing-ALT initializer steps/four local
approvals and production heartbeat. Program/PD/all 16 targets begin absent;
13 fresh maps, 633 account records and 46 ordered CPIs (41 initializer) match
root/separate literal audits. Initializer measures 992,404 CU/3,833,006 loaded bytes;
same-H2 final 104,027,480 and G0 final 1,008,434,960 include G0-only buffer refund.
Four builds/three processes remain preserved: first compile failure, pre-Bank JSON
precision failure, nine-step partial process halted on a harness ALT-order guard,
and final complete pass. These are not discarded or relabeled production failures.
Fixtures/unsigned Bank 4.2 do not prove upload, live guardian control, recipient
setup, whole lifecycle or Testnet 4.4 replay. No artifact/bootstrap trust/real Clock
anchor is selected; direct Deploy-CPI invalidity is unchanged. Continue consolidated
exact package preparation under the existing mandate; conditional permission stays
readiness unmet/no live trigger, M4 open/unwaived and stopped drafts/consumed scopes
untouched. No new founder decision or live action. See [startup evidence](PIV1_TESTNET_STARTUP_GOVERNED_INITIALIZER.json).

D-048 technical continuation (2026-10-21 Europe/Warsaw): one public offline
consolidation and seven host groups pass, with root/separate actual audits of
949 unsigned sizing packets/963 zero slots, all 936 ELF Writes and 975 conditional
cashflow rows. Root makes 41 read-only RPC requests/seven HTTP calls; 15 actual
representative quotes plus 934 unquoted Write projections give 4,815,000 projected
fees. Same-H2 required envelope 4,594,387,560 includes one required 650,240 residual;
conditional headroom is 102,076,760. The 8,569,960 buffer refund is G0-only.
Both recipients and vault 0 are absent; only two recipient credits are modeled.
No source vault-floor predicate is invented, and the absent-vault runtime case
remains unproved. Historical final blockhash validity cannot establish a complete
upload lifetime. No new Bank/build/private/sign/simulation/send/funds or selection;
prior local runtime and all failed-probe records remain retained. Continue the exact
startup trust/version/funding/lifetime/resume package under the existing mandate;
D-048 remains conditional/readiness unmet/no live trigger, M4 open/unwaived,
stopped drafts untouched and consumed scopes unrenewed. See [consolidated evidence](PIV1_TESTNET_CONSOLIDATED_STARTUP_BUDGET.json).

D-048 technical continuation (2026-10-21 Europe/Warsaw): one offline pinned Buffer
upload-resume client and eight host groups pass with separate source/actual review.
Root audits 67 standalone unsigned CLI wires and three complete 936-chunk reports;
a negative CLI rejects a late conflicting chunk before any stdout. Synthetic host
replay reconstructs all 936 writes in 15 bounded batches, preserving matched bytes.
Explicit u64 lifetime margins are unverified declarations, not throughput or live
confirmation. No automatic create/deploy/handover, Clock binding, trust selection,
RPC/signing/simulation/send/funds/build/Bank action or consumed-scope renewal occurs.
The pre-execution test expectation/parser corrections are retained; no unexpected
application failure occurred. Existing production/economics, artifact and four
selected package sections remain unchanged. Continue the exact remaining readiness
package under retained conditional permission, READINESS UNMET / NO LIVE TRIGGER;
M4 stays OPEN_UNWAIVED and stopped drafts untouched. See [upload-resume evidence](PIV1_TESTNET_UPLOAD_RESUME.json).

D-048 technical continuation (2026-10-21 Europe/Warsaw): one new guarded host
build and positive local startup pass with governance vault0 genuinely absent
from genesis and all 13 full maps. Root/separate actual audits verify 14 absence
records, 620 accounts, 722 evidence rows, 11 successful entries/23 zero slots,
115,000 local fees and 46 ordered CPIs (41 initializer). No third funding is added;
all 16 source-derived PIV states and H2/G0 cashflows remain exact. New initializer
loaded bytes are 3,832,942; earlier 3,833,006 remains historical funded-vault proof.
Only this concrete local fixture gap closes. Bank 4.2/recipient/Buffer/Clock
fixtures and unsigned transport are not public Testnet 4.4/control proof.
A bounded [startup phase and decision plan](PIV1_TESTNET_STARTUP_RELEASE_PLAN.md)
now separates the pending exact-candidate/temporary-G0 trust choice and supported
local M4 deliverable acceptance with reservation from technical preflight and
exact live scope. Neither decision is inferred: M4 stays technically incomplete
and its stopped operation/criterion remain untouched/open/unwaived. This is
preparation under retained conditional D-048, not renewed deployment permission,
funds/authority scope or a live trigger. No new RPC/private/key/sign/send/live
funds/authority/deployment, production/economic change or Mainnet action occurs.
Normal reviewed integration publication only; consumed scopes are not renewed.

### D-049 — CONFIRMED — Exact Testnet candidate/bootstrap selection and limited M4 acceptance; preparation only

2026-10-21, after reviewed integration `7a35238`. The founder explicitly confirms A and B at the exact limited scopes in [startup release plan](PIV1_TESTNET_STARTUP_RELEASE_PLAN.md). The [public preflight record](PIV1_TESTNET_STARTUP_PREFLIGHT.json) preserves the complete verbatim statement and separate evidence.

A selects the exact894,552-byte artifact SHA-256 `e29735e1467da98ecddb1eea9fd25abaffa4a450bd899ddc137f7d8c0da35b99` for dedicated disposable Testnet Program `GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux`, and accepts disclosed temporaryG0 native bootstrap/Buffer mutability until inclusion with intended atomic handover to canonical Squads vault0. The founder acknowledges that outer endorsements are not on-chain4/6votes/hash enforcement and same-VPS custody is not independent. This selects a future recipe, not execution/authority-transfer permission. Direct loader Deploy CPI remains INVALID_DIRECT_DEPLOY_CPI_DO_NOT_EXECUTE.

B accepts **SUPPORTED LOCAL M4 DELIVERABLE WITH THE EXPLICIT INTERNAL-CALLEE-FAILURE EVIDENCE RESERVATION** only. M4 remains **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**. The missing test is neither passed nor waived; no circumvention, inspection/retry/rephrasing/rerouting/execution of stopped operations/drafts is authorized. Technical completion and final functional acceptance remain separate.

Continue authorized M5 preparation and independent readiness review: artifact provenance, current Testnet state, transaction feasibility, authorities, signatures and funding requirements. Resolve routine technical implementation within the mandate without repeated questions. **No signing, deployment, additional fund movements, authority transfers or Mainnet operations are authorized. Present the completed exact final package and request separate explicit authorization before any new live operation.** One such future authorization may cover its exact bounded multiple-transaction scope; no per-command approval loop is imposed. D-048 is retained historical conditional permission, not a trigger overriding this newer instruction; consumed scopes are not renewed. Main publication remains separately gated.

Root and separate review check current public/preparation evidence; 39 read-only RPC/7HTTP do not prove signatures/control, Testnet whole-runtime equivalence, current/future spending authority or live readiness. The single M5 register remains authoritative; public package NOT READY. No economic invariant, stack/dependency or missing technical criterion changes.

### D-050 — CONFIRMED — Founder-authorized main publication including READMEs

2026-10-21, after reviewed integration `5663d6880e5d15e85649e5bf7741dba78cb4e10f`. The founder explicitly requests: “met a jour le main sur github stp oublie pas les fichier readme stp”.

This authorizes normal fast-forward GitHub main publication of the 25 reviewed integration commits after `824342de0bfd156dd3c6b41a6eed9744a3a2c1e7` through `5663d6880e5d15e85649e5bf7741dba78cb4e10f`, plus this separately reviewed publication/README checkpoint. Git and `/tmp/piv1-main-publication-20261021-a/publication.json` record the resulting exact main/integration identity. Protected Task 2.3 remains `3677fee97e3617ee65e2828d222008ba0952bb3e`. No force push, history rewrite, release or tag is authorized.

The main and CLI READMEs retain the current M5 capabilities/evidence and explicitly distinguish this publication from readiness; program/test READMEs point to the current canonical state while preserving their historical scope descriptions. Existing task implementations, tests, local runtime and public chain results are retained, not rerun or refreshed for this publication. Reviewed failed/blocked/expired evidence remains historical evidence, never an executable alternative or readiness pass.

Publication is not broader founder delivery acceptance, economic change, M4 closure or a waiver. M4 remains TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public package remains NOT READY / READINESS UNMET / NO LIVE TRIGGER. D-049's separate explicit completed-package live-operation gate remains mandatory. No stopped operation/draft or consumed scope is reopened; no keys/private wallet reads/signing/simulation/send, funds, authority transfer, deployment or Mainnet operation is authorized by this request. Subsequent development returns to reviewed integration publication unless separately authorized for main.

### D-051 — CONFIRMED — Shared source wallet and external faucet funding clarification

2026-10-21, after integration `6b5e2b2`. The founder states personally adding 10 Testnet SOL from the faucet at approximately 04:00 local on October 21 and identifies`4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna` as a shared operational Testnet wallet regularly replenished for PIV1 and other projects. The founder requests public verification, exact reconciliation and classification as external faucet funding unrelated to PIV1 principal/yield, while preserving all historical records/security checks. Legitimate external deposits must not be treated as unexplained protocol behavior. This instruction explicitly grants no new signing, transfers, deployment or spending.

[Reconciliation and public evidence](PIV1_TESTNET_EXTERNAL_SOURCE_RECONCILIATION.md) verify two finalized 5 SOL System transfers at 454930106/454930140, real raw-message signatures, external sender-paid fees and 128,763,968,087+10,000,000,000=138,763,968,087lamports. Public UTC times02:06:06/02:06:14 match04:06 in the project Europe/Warsaw timezone; the founder’s local timezone was not separately specified. Faucet UI/service/human attribution is the founder’s statement, not proved by a System instruction. The current official finalized balance at 454985153 is138,763,968,087; no whole-package/current control proof follows.

This resolves only that precise source discrepancy as external shared-wallet funding: zero PIV1 principal/pending contribution/yield credit or exclusive project allocation. Original STOP/expectations/raw evidence/journals and prior descriptions remain unchanged; no silent rebind or positive replay. Future source operations require fresh contextual prestate/sufficiency and exact scoped debit/fee checks, while protocol custody/security checks remain strict. No blanket indefinite shared-wallet balance lock is inferred, no executable guard changes here, and unrelated older deposits are not retroactively attributed. No new live authority, consumed-scope renewal, main publication or M4 waiver. D-049 remains binding; M4 TECHNICALLY INCOMPLETE/OPEN_UNWAIVED, M5/public NOT READY/NO LIVE TRIGGER.

### D-052 — CONFIRMED — M5 concrete release-blocker convergence priority

2026-10-21, after integration`ca84d4f`. The founder prioritizes the first safe, founder-approved PIV1 Testnet deployment: close concrete remaining release blockers rather than add validation infrastructure. Reuse reviewed evidence/passing tests when relevant source/artifacts are unchanged. Do not create new micro-tasks, exhaustive matrices, auxiliary tools or documentation layers unless they address a demonstrated release blocker; name each blocker and measurable completion condition. Preserve all security/accounting/authority/transaction-integrity/rollback requirements and acceptance criteria.

Complete actual Clock binding, public-state verification, signer/submission/confirmation/recovery workflow, exact resources/funding and final independent readiness review. The shared-source faucet request is already resolved by D-051/public evidence; retain external classification and historical accounting. Use GPT-6.1 Sol High for routine work with proportionate separate review. Once ready, STOP and present only the exact proposed deployment, costs, authorities, remaining risks and required founder authorization. This message authorizes no new live signing/deployment/funds/authority operation, no M4 waiver or main publication; D-049 remains binding.

The founder subsequently asks whether work is finished because they need to sleep. Save an honest WIP checkpoint and stop; do not label the unfrozen operator draft, partial review or unexecuted tests validated. M4 remains TECHNICALLY INCOMPLETE/OPEN_UNWAIVED and M5/public NOT READY/NO LIVE TRIGGER. Resume from the documented source/handoffs and existing evidence when the founder returns.

### D-053 — CONFIRMED — Founder-authorized main publication of reviewed M5 continuation

2026-10-23 Europe/Warsaw, after integration `3b79bb3842a50579f14ee913f5fe5b799c2867bf`. The founder explicitly requests publication of validated work to GitHub main and updates to all relevant documentation/READMEs. This authorizes normal fast-forward of the seven reviewed development commits after main `e2bb2a3ad8a0d81201c7b03e6788768c680d3e5d` through `3b79bb3842a50579f14ee913f5fe5b799c2867bf`, plus this separately reviewed documentation/publication checkpoint. The sequence covers composed governance/Clock readbacks, D-051 external faucet reconciliation, the retained paused-work record, the release operator, typed runtime rules, the canonical 949-packet manifest and durable signer-request/response binding. The paused draft and failed intermediate runs remain historical records; the reviewed final state controls publication eligibility. No unreviewed draft or later implementation is included.

The root/CLI/program/test READMEs and canonical current-state guidance accompany this publication. Git refs and `/tmp/piv1-main-publication-20261023-a/publication.json`, backed up under `/home/jerem/piv1-pilot-checkpoints/main-publication-20261023-a`, record the actual final main/integration commit. Protected Task 2.3 stays `3677fee97e3617ee65e2828d222008ba0952bb3e`. No force push, history rewrite, tag or release is authorized. Later development returns to reviewed integration-only publication unless separately authorized for main.

This publication is not broader founder functional acceptance, M4 closure, a waiver or deployment authorization. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 still requires separate explicit authorization of the completed exact live package. Actual signer backend/key control, phase-time resources/funding/lifetimes, practical upload/evidence scheduling and final independent readiness remain open. Existing source/test/runtime/build/state/price evidence is reused without rerunning unchanged suites or refreshing chain state. No new keys/private wallet reads, signing, simulation, RPC/send, funds, authority, deployment or Mainnet operation follows. Economic requirements, selected artifact, accepted addresses and stopped operations/drafts remain unchanged.

### D-054 — CONFIRMED — Bounded instruction simplification and M5 complexity/convergence review

2026-10-23, after integration `1553a5c`. The founder requests verification of actual Codex instruction loading and `project_doc_max_bytes`, and one bounded separately reviewed documentation simplification if truncation/overload exists. Keep root `AGENTS.md` short: permanent safety, authority boundaries, current priorities and canonical links. Preserve unique approved requirements, decisions and historical evidence in existing records; do not silently alter them.

Prioritize the real Testnet signer/transaction lifecycle, current block-height validity, remaining startup phases and final readiness. Reuse reviewed evidence; add no infrastructure, validation framework, exhaustive synthetic matrix or general-purpose abstraction without a demonstrated release blocker. Preserve necessary signer/authority/transaction-integrity/accounting/replay/recovery controls. Evaluate official Solana tooling as a simplification candidate, but do not replace the founder-approved atomic bootstrap or governance sequence without explicit review and authorization. No production line-count refactor, economics/state-layout/governance/accepted-security change, retained-evidence deletion or unauthorized live operation. Continue bounded preparation only; this directive authorizes neither deployment nor new main publication and does not waive the M4 reservation. D-049/D-052 remain binding.


### D-055 — CONFIRMED — One bounded native-only qualification grant and STOP before native

2026-10-24, direct founder reply **“on avance”** to the exact native-only authorization request after reviewed integration `687e94788703a55abafb67d00c362f16903d7414`, qualification reference SHA-256 `08b3612953962bdaec87b041b432dd5ab84111de2be05574c8901006bd1b8eb6` and selected proposal index `34ecbbda92aa09bdfdaa37aea9672b32d4af723e705336f15335d4c8a932ff48`. Root records the literal/context in `/tmp/piv1-m5-native-qualification-20261024-u/founder-approval.json`, SHA-256 `39e4b551b44dfaf6926ee0e7199381a894829fe7dd1c7d10c46e6bace4a25d61`. The grant covers only that one qualification sequence: two specified public genesis/zero-invalidity reads, exact approved profile construction/six existing Testnet keys, at most one local native invocation, direct verification and STOP; zero spending/submission/deployment/Mainnet. It is not broader acceptance, an economic/security/governance change, an M4 waiver, main publication or startup/deployment authority.

Root executes the separately reviewed 12,310-byte one-shot recipe SHA-256 `97e53b0559fa69d46b8e4201fc7c9b8b01b74db0b9c652adcabbc5af22e9892e` once. Both corrected unexecuted candidates remain preserved. The two official read-only HTTP 200 observations confirm exact genesis and zero-blockhash `false` at finalized context `456111054`; the run stops `STOP_BEFORE_NATIVE_NO_RETRY` at `PRIVATE_PROFILE_PREPARATION`. The immediate executed flag reports `profileCreated:false`, not a subsequent private-filesystem inspection. No native-attempt/backend invocation, key-content read, new signature or native timing proof occurs; fees/rents/funding, simulation/send/funds/authority/deployment/Mainnet remain zero. Approved directory metadata preparation may have occurred; the failing protected-directory/exclusive-creation precondition is unlocalized and no specific permissions defect is established.

Independent public-receipt review `/tmp/piv1-m5-native-qualification-20261024-u/actual-execution-review.json`, SHA-256 `bb1588be79e5582e7c8c82e891ffe0dd6560d3cdc22f5a999b012340dcaa6f2b`, confirms this STOP only. Verified public backup: `/home/jerem/piv1-pilot-checkpoints/m5-native-qualification-20261024-u`. Preserve original approval/start/raw/result/candidates and STOP unchanged. The bounded run grants no automatic retry, repair, alternate profile, receipt renewal or later private/native action; unexercised signing capacity is not renewed authority. Proposed next work is metadata-only diagnosis of the exact already-mapped parent chain/fixed output leaf under its own recorded scope, with no key contents/discovery/permission changes/profile creation/RPC/signing; none is performed or authorized by this failed run. Actual control/lifetime/resources/funding/Clock/final readiness remain OPEN. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049 remains binding for any later exact live package.


### D-056 — CONFIRMED AND CONSUMED — Fresh native-only qualification

2026-10-24, direct founder reply **“j'autorise on avance”** to the exact fresh native-only request after reviewed integration `b5a68536c1dc025755e67ff233efaf6a16afcbba`, reference SHA-256 `be4c8ef71bc2909e520663c95ebe0b70bd502a797ec3bbf24add3776ae09fca1`, selected index `ab1fdd8ca06e17a8ed6d6338f42748059168b6ada837367ed1294e0ea968edae`. This separately grants exactly two public genesis/zero-invalidity reads, exclusive exact private profile creation and six pinned existing key reads, one unchanged native invocation, separate direct packet verification and STOP; zero spending/send/deployment/Mainnet. It does not reopen D-055, adopt old requests/receipts/profile/journals or grant new keys, governance/economic changes, main publication, startup or an M4 waiver.

The fresh reviewed recipe runs once and succeeds: official genesis matches, zero blockhash is invalid at finalized context 456122694; the exact profile is created outside Git and all six actual fixed-message signatures verify both in the backend and separate pinned checker. Native 1.5890168603509665s/checker 0.13350068219006062s are component observations only. Result `/tmp/piv1-m5-native-control-20261024-z/execution-result.json` SHA-256 `7a2570565eef064fad69b73c9bb61c79ae3221a0db3d19152c5e870dd72bd0a9`; signed-wire SHA-256 `f5e31cd1a3af8022897ce1d15773b9a3a408ecefe5dd02af45aa1b4cbea907e5`; public-only backup `/home/jerem/piv1-pilot-checkpoints/m5-native-control-20261024-z`. Keys/private profile/concrete private paths are excluded from Git/public evidence/logs/chat; no new keys, simulation/send/funds/authority/deployment/Mainnet occur. The one-attempt grant is **CONSUMED / STOP**, with no renewal/retry/resign/receipt adoption or further private action.

This establishes exact native key/message control only, not independent custody, live operator trace/import/replay, authenticated valid original lifetime/height, Clock, phase-time resource/funding, Testnet execution or final readiness. All six keys remain on the same VPS. Prior source/artifact/runtime/50-group evidence is reused without rerun or broadened scope. D-049 final exact live-package authority remains required. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.**

### D-057 — CONFIRMED — Founder-authorized main publication of 34 reviewed continuations

2026-10-24, after reviewed integration `14df40afdc6a55ba8ce91de27536c59ac4f16115`. The founder explicitly requests: “publie ce qui est pas encore sur main pense a bien mettre à jour les fichier.md”.

This authorizes normal GitHub main fast-forward of the 34 reviewed integration commits after `b7e30b215b14233a8d42c9318521ea9b5603359a` through `14df40afdc6a55ba8ce91de27536c59ac4f16115`, plus this separately reviewed Markdown/canonical publication checkpoint: 35 commits total. Root commits and pushes the reviewed checkpoint on integration, fast-forwards main to that exact reviewed final tip, pushes main, verifies both remote tips and protected Task 2.3 `3677fee97e3617ee65e2828d222008ba0952bb3e`, then leaves integration checked out. No force push, history rewrite, tag, release or unrelated publication. The actual final commit/remote checks are recorded in `/tmp/piv1-main-publication-20261024-ag/publication.json`, with public backup `/home/jerem/piv1-pilot-checkpoints/main-publication-20261024-ag`; separate final review is required before publication.

This is Git publication only, not broader founder acceptance, M4 closure/waiver, a lifetime solution or live authority. M4 remains TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER. PyPy remains rejected, D-056 consumed/STOP, and supported original-hash validity with at least 40 remaining heights at dispatch remains OPEN, followed by coherent public state/Clock/resources/funding and final readiness. Only the current VPS is available. Production program, economics, dependencies, artifact and all source-bound passing/failed evidence retain their scopes; no unchanged test/build/runtime/lifetime/chain operation is rerun for publication. AC19/19 remains the retained gate at operator `8b83fbd…`; earlier AA33/35 and S50 results retain earlier source bindings. No credential/private/key access, new signing, simulation/send, funds, authority transfer, deployment or Mainnet operation is authorized here. Stopped drafts and consumed scopes stay untouched; D-049 separate exact completed-package live approval remains mandatory. After this completed sequence, routine development returns to reviewed integration publication and further main publication needs separate authority.

### D-058 — CONFIRMED — Exact conditional Testnet startup grant; activation and initial phase finalized

2026-10-24, direct founder reply **“j'autorise, on avance”** to the exact published AT v2 conditional card at integration `7d65b315116045149ef3f1b9ac5b14c9efbb58fe`. This is the separate exact live-package grant required by D-049, limited to commitment `016339f1d3cb442cff2e498a5ef5e0329b1f7343f36df78269e2fa6f77f0dd29`, unsigned manifest `8124788c7241be115525b3143abed53bd346e318b1ff70297e326ba118e1c761` and inert activation proposal v2 `62c1f4ef29da4c3b161fed619850b6c8a4ffc1dd488c04ec5aadfb95bba69eb9`. Current operator `e356a0fb152eb6b2684bc1064ea8e984004b59c6303b73b8c1021c7218022114` and backend `88138f40cc24e83c46474318f89f06713dbde84da45e1f119a786ceeaadf36e4` remain pinned. **AUTHORIZED EXECUTION STARTED / PHASE 0 FINALIZED / REMAINDER PENDING**: initial approval was guard-pending; the actual continuation below records only one completed startup phase, not program deployment or whole-startup completion.

The grant covers only official Testnet/genesis `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`, selected 894,552-byte ELF `e29735e1467da98ecddb1eea9fd25abaffa4a450bd899ddc137f7d8c0da35b99`, exact existing Program/ProgramData/Squads/vault 0/ALT/recipients and six public signer selectors in the approved card. Preserve six guardians/4-of-6 and the accepted temporary-G0 atomic-bootstrap exception. Exact scope: one Buffer create, 936 Writes, one atomic bootstrap/final vault 0 authority handover, one two-recipient packet, nine existing-ALT initializer phases and one paused activity-only heartbeat: 949 packets, no extra attempts. No shared-source funding/top-ups, ALT recreation, later economic lifecycle, unplanned authority repair or Mainnet. Future fees remain capped at 4,815,000 lamports with exact per-phase limits; historical setup cap 30,000/actual-reserved 25,000 remains separate. Conditional H2 required 4,594,387,560 includes the 650,240 residual once; fresh actual deficits/rents/fees/balance floors remain mandatory. The 8,569,960 governance refund belongs only to G0, not H2.

Under this grant only, root may perform the approved guarded fresh profile/private activation for the same six existing dedicated disposable Testnet keys, opening only required keys per packet; no discovery, new keys, substitution or consumed D-056 profile adoption. Hash actual fresh immutable profile bytes before canonical v2 authorization. Calculate expiry once as `floor(host activation Unix time)+43200`; no automatic renewal, extra budget, completion ETA or original-blockhash extension. The current public template remains expired `0`/profile hash `null` until actual guarded materialization. Original AR parent must remain at its exact original path/tail; no backup adoption/reconstruction. After recipients and before initializer storage/votes, use existing PROFILE/SEAL/BIND_SEAL and PRE/POST-vote gates with fresh official Clock and frozen payload/roles/indices. Preserve all source/raw/account/Clock/auth/fee/rent/funding/resource and original >=40-height checks, capacity reservations and 2 GiB free plus declared headroom.

No standalone signed simulation. Each permitted send retains `skipPreflight=false`, finalized preflight and `maxRetries=0`, after durable INTENT. Resolve only original signatures/raw wires/fees/exact finalized poststates; retain pre-C A/response HOLD or post-C intent/UNKNOWN/refusal as actually reached. No automatic resend/replacement, dependent progression while unresolved or receipt renewal; original RECOVER may use the same expired original authorization. Guard failure, lost response, missing parent/history or unexpected state means STOP/HOLD with evidence preserved. This grant authorizes no bypass or routine per-command enlargement.

M4 remains **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**. Retained Bank 4.2 fixtures are not whole-Testnet 4.4 empirical sufficiency; same-VPS custody is not independent custody, and G0 Buffer mutability persists until atomic inclusion/final handover. The original AT no-B-I/cache noncompliance and corrected confirmation remain immutable. M5 stays **NOT READY for the unperformed remaining stages**; approval is not activation, deployment, broader functional acceptance or an M4 waiver. D-055/D-056/D-057 and all old stopped/consumed scopes remain unchanged. No new main-publication authority is granted. Root owns sensitive execution and phase receipts; this documentation task performs none.

**Actual AU continuation (2026-10-24).** Fresh official public preflight/audit passes at coherent account context 456418601. Root activates the fresh exclusive AU profile and canonical receipt `509c2d30cef07cc25bb2a54b34e51101dd0b92938bbf745c821106222a0e2523`, activation Unix 1792874773/expiry 1792917973 (43,200 seconds once, no renewal), then existing CREATE and one real initial CAPTURE_SIGN_SEND. Original RECOVER finalizes `startup_0000` at slot 456420214/full context 456420453: completedPhases 1/tail `b90332ac1b6461377a716bd04163cf14dfa6609a454cbe72957d57c99d0ee25f`, actual/reserved fees 10,000, Buffer rent 4,545,162,360, exact loader header and all 894,552 payload bytes zero. Original remaining heights 148/128/111 pass >=40. Only G0/H2 are required on this packet; no all-six native/whole-949/deployment/final-authority proof follows. Independent public actual review `/tmp/piv1-m5-authorized-startup-20261024-au/independent-initial-activation-actual-review-v1.json`, SHA-256 `80517ced19268b4656e43abf8d0e1c5c28b596ba7f67df6bf57152738c6071b5`, passes. Next only ordered upload phases 1..936 after one existing-API glue source review/checkpoint, same active receipt, one send/one recovery per phase, no automatic polling/retry/resign/resend/renewal/resume; stop before bootstrap. Root owns all sensitive execution; this writer performs no private/live action. Preserve original AT correction and consumed scopes.


**Subsequent authorized upload — STOP/HOLD (2026-10-24).** After the phase-0 checkpoint at integration `0e79565b429d931ef016c62aafe53df5771c5de6`, one reviewed upload invocation finalizes Writes 1..9 (10/949 phases total, 8,604 last-verified payload bytes), then phase 10 refuses `post_intent_lifetime_margin` at original margins 147→126→36 against unchanged >=40. No phase-10 send request follows. One original-only RECOVER returns UNKNOWN at record 54/tail `8e5cf7b6aa2be23bd6ed08a0fa652a4f58d4141310043b8db5f13e76e8e58a18`, actual fees 55,000/reserved 60,000, cursor 10. Official status is null at context 456428006; the transaction reply omits both result/error, correctly causing collector `rpc_result_error` and UNKNOWN, not permanent noninclusion proof. Preserve original A/response/C, signature and all evidence. The unchanged receipt/expiry does not permit replacement/fresh hash/retry/renewal or manual terminal override to clear HOLD; no further live call, automatic upload resume or dependent progression is selected. Next is reviewed recovery design preserving criteria, not an invented waiver. Scoped actual evidence/HOLD review is complete; the public backup is retained and byte-compared; phase-0 grant and all historical records remain intact. No program deployment, main change, M4 waiver or whole-startup completion follows.
### D-059 — CONFIRMED — Single retained phase-10 exception preparation and review; no live authority

2026-10-25, direct founder reply **“j'autorise, on avance”** to the separately reviewed recovery proposal at integration `8375ce45960dcb60f69022002cc9962dc5c94599`. The question explicitly covered implementation and separate review of an exception limited to retained AU `startup_0010`; it explicitly excluded send authority. This authorizes bounded technical preparation of that exact new policy, not live selection, automatic retry, deployment, authority/fund operations, keys/profile access, main publication or an M4 waiver.

Scope remains the same existing Buffer/G0, selected 894,552-byte artifact SHA-256 `e29735e1467da98ecddb1eea9fd25abaffa4a450bd899ddc137f7d8c0da35b99`, and only its 956 bytes at offset 8,604. Preserve the original 55-record chain/tail `8e5cf7b6aa2be23bd6ed08a0fa652a4f58d4141310043b8db5f13e76e8e58a18`, UNKNOWN/signature/wire and possible 5,000-lamport fee; no manual terminal, source/receipt rebinding, old-parent adoption or broader Write exception. Expired D-058 is not renewed. The unchanged original controller retains original-signature-only recovery and cannot consume a preparation proposal as execution authority.

The bounded implementation must produce an inert exact one-Write proposal with explicit immutable lineage and retained fee uncertainty. Fresh complete public state/Clock/expiry/funding/fee/lifetime >=40 checks and source-reviewed live successor/accounting integration remain mandatory; fixed downstream G0 balance predicates cannot silently treat the possible historical fee as zero. A completed separately reviewed exact live package and separate explicit live authorization are still required. M4 remains **TECHNICALLY INCOMPLETE / OPEN_UNWAIVED**; M5 remains **NOT READY / NO LIVE TRIGGER**. See the [recovery assessment](PIV1_TESTNET_STARTUP_RELEASE_PLAN.md#au-recovery-design-assessment--open-2026-10-25) and current [pilot checkpoint](PIV1_PILOT_STATE.md). Earlier dated OPEN/refusal clauses retain their pre-D-059 scopes.

Technical continuation after `fb9d10ef1182abb26f651b1a1a0a5628bce6c183`: the founder again replies **“j'autorise, on avance”** to the implementation/controller-handoff checkpoint. This continues bounded preparation under D-059/D-026; it grants no live scope. The isolated one-Write API uses its own source-bound journal and fresh outer authorization, plus an explicitly nested fresh v2 receipt naming the unchanged original backend/core as compatibility libraries. It does not run the old controller or rebind its expired receipt/history. Physical old debit branches 55,000/60,000 select exact balances only; the old 5,000 uncertainty stays reserved. The canonical schedule already includes phase 10's fee, so after one new 5,000 fee the exact downstream adjustment is 0/5,000, not another unconditional 5,000. Later startup progression remains disabled pending reviewed conditional handoff and the complete fresh live package. The local launcher receipt boundary is not cryptographic founder authentication.

Technical continuation after `b9f0e13c6d40ca894f07d9e6f94aa485474aa52c`: the founder again replies **“j’autorise, on avance”**; D-026/D-059 preparation only. The separately reviewed suffix extension preserves the original UNKNOWN/5,000 debt and genuinely reuses immutable controller operations inside its own explicitly seeded context, after the exact new phase10 FINALIZED proof. The old active journal is never resumed. The original one-Write API stays unchanged and cannot progress dependents itself. Source-native conditional phases11..948 are preparation, not an additional Write exception or execution grant. Complete fresh public state/Clock, original-lifetime scheduling, exact resources/funding and independent readiness for the phase-10-only card. No live request is ready. Only after a separately authorized real new phase-10 FINALIZED terminal may the actual suffix package/tail and separate exact suffix grant be completed; no invented future tail or expansion of a one-Write grant. No sensitive operation, main grant, economic decision or M4 waiver follows.

### D-060 — CONFIRMED — Founder-authorized main publication of the reviewed M5 continuation

2026-10-25, direct founder request **“met a jour le main sur github stp”** after integration `dcb56790d496b5b1ba057fae6d260d209cfacba1`. This authorizes normal fast-forward publication of the34 reviewed integration commits after main `2c10794c63cdbe09a35d1566e9d21734a2bb7548` through that integration tip, plus one separately reviewed documentation/publication checkpoint. The range includes compound release/replay work, retained authorized startup/STOP evidence, the isolated phase10 preparation and strict private RPC route. Operator, transport and signer tooling changes are included; no on-chain program, economic rule, dependency or selected ELF change is made by this publication.

Update the root/CLI READMEs and existing canonical checkpoints. Reuse applicable source-bound gates and separate reviews; do not rerun unchanged tests, builds or public observations. BO31 Python host groups and7 fake bridge tests apply only to their recorded current source scope, not a new whole-project or public-runtime pass. Failed/blocked/expired evidence, original UNKNOWN/possible5,000-lamport fee and all historical decisions remain unchanged. Optimized admission/performance is unmeasured after the split-slot refusal; the complete ten-account JSON-RPC capability and exact phase10 live card remain OPEN.

The external public publication record is `/tmp/piv1-main-publication-20261025-bp/publication.json`, backed up under `/home/jerem/piv1-pilot-checkpoints/main-publication-20261025-bp`; actual final commit/remote refs are recorded only after execution. Protected Task2.3 stays `3677fee97e3617ee65e2828d222008ba0952bb3e`. No force push, history rewrite, tag, release or unrelated publication. Return to `integration/piv1-testnet` after the exact reviewed main update; this scope grants no standing authority for later main publication.

Publication is not broader founder functional acceptance, M4 closure or waiver, public readiness, signing, submission, funding, authority transfer, deployment or Mainnet authorization. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.** D-049/D-059 and all consumed/stopped scopes retain their exact boundaries. No new sensitive/live operation is performed for this request.

### D-061 — CONFIRMED — Address-based SOL beneficiaries, signer-owned KIF and existing rent protection

2026-10-26, the founder explicitly applies the consolidated v2 directive in the existing pilot workflow after main/integration `d20560807450117b95b1f9135bba181e00325775`. It replaces the earlier recipient-profile and address/KIF/rent drafts, not unrelated requirements. Development, proportionate local validation, canonical documentation and later provisioning preparation are authorized; no live operation, private/public-network key generation or access, signing, funding, authority operation, deployment, migration or new main publication is granted. The safe pre-edit checkpoint is `/home/jerem/piv1-pilot-checkpoints/address-payments-kif-rent-v2-20261026-a/baseline.json`.

Two independently configured public keys receive native SOL: HTFP SOL vault and Team Owner/HTFPO pool (the future HTFP Owner component, distinct from $HTFP). Initialization/replacement remain authenticated current4-of-6 governance with exact instruction-byte binding; permissionless callers cannot redirect payments. Remove recipient-only Squads membership/derivation witnesses, fixed owner, empty-data, on-curve and deployed-program/profile requirements. Existing Squads destinations remain ordinary approved addresses. Preserve exact configured/frozen keys, writable/runtime requirements, protected-role isolation, checked amounts, fixed native System transfers, intra-payment owner/data/balance integrity and atomic rollback. No receiver CPI, signature, initialization, callback or downstream accounting is implied. Prepared rounds retain old keys; only later rounds use replaced Config addresses.

The recorded entitled guardian must be both runtime signer and the exact KIF payment destination. There is no separate payout address, delegation, transferable claim or heartbeat payment. Eligible program-owned/nonempty accounts and PDAs may sign via their deriving program's genuine invoke_signed CPI. The outer payer/human is not substituted for the recorded key. Preserve fixed30-day periods, activity-before-snapshot, equal conservative allocation/carry, zero-active behavior, independent earned claims during pause and original reward ownership across approved Squads replacement plus PIV synchronization. New identities inherit no old debt or retroactive eligibility. This narrows the older optional alternate-destination wording in K-012/master11.5; all other K-012 constraints remain.

Rent clarification preserves the existing runtime-derived protection and classifications, not a new economic reserve, historical maximum, rent engine, realloc system or registry. Permanent versus temporary custody, future receiver obligations and any future resize's explicit external funding requirement are defined once in master13.13. No resize is needed or authorized by this change. Existing exact percentages/net costs/rounding/principal/HWM/pending/carry/rent/recovery/cadence/six guardians/4-of-6 remain unchanged.

Future Testnet staging may reserve two still-unselected HTFP/HTFPO Program IDs, derive stable vault PDAs and pre-fund them externally before compatible applications exist. Preparation only: no placeholder program, new operational wallet or key generation. Reuse the shared source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna` through reviewed payer roles only after later actual cluster/control/sufficiency checks and exact authorization. IDs/seeds/addresses/rent/deficits remain OPEN until genuinely selected/measured. Native receiving is not application accounting; funds may be inaccessible until compatible programs are deployed. Setup never reduces beneficiary percentages, principal, KIF or carry.

Implementation must version changed instruction bytes explicitly and preserve persisted layouts where possible; no old signed-byte reinterpretation or live migration. A new binary has its own reviewed identity and cannot inherit D-049's selected historical artifact, partial Buffer, signatures, source/message pins or consumed grants. Keep the old UNKNOWN/possible5,000-lamport fee, journals, stopped operations and all historical evidence unchanged. Existing coherent-RPC/provider work remains separate; no purchase, endpoint change or admission weakening. Focused separate review and actual host/SBF/resource plus representative local System/PDA runtime evidence are required before technical completion; historical rent/closure evidence retains its exact scope. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.**

### D-062 — CONFIRMED — Exact disposable Testnet receiver identity reservation only

2026-10-26, after reviewed integration `106b3a354c00db4f89feb1ca90af6665823f9868`, the founder replies "oui j'autorise on avance" directly to the completed exact generation-only card `D061_RECEIVER_IDENTITIES_20261026_A`. This is the narrow exception to D-061's no-generation boundary: at most two local disposable Testnet-only Ed25519 Program-ID attempts, one future HTFP and one future HTFPO, and one `sol-vault` seed under each separate ID for its public PDA/bump. Exact recipe SHA-256 `160bd29cf955ff9d53fc420c349bd853b0f1950d312e825cfee96086d3bf95eb`; runtime pins SHA-256 `d50acca89b5304b65bc31db63caa2465c9008bf02d4812a6e854b144bd6c32af`. No other key/control/economic decision changes.

The scope completed once and is consumed. Public results are canonical in the [pilot checkpoint](PIV1_PILOT_STATE.md) and `currentCandidateRebinding.futureBeneficiaries`; receipt SHA-256 `992f177d7b517493837d6d95b8b903eb6f088d1ca942c91eb0f08b33230068d8`. Private storage and key contents remain outside Git; a recipe inspection exposed directory-location metadata in a tool result, without key bytes or private-file access. This grants no recovery/private reopening, retry, replacement or third identity. Same-VPS custody is not independent custody; Testnet-only is policy, not cryptographic cluster lock.

This authorizes no signing, RPC, transaction, fund movement, prefunding, account/program deployment, authority transfer, Mainnet action, new PIV artifact selection, main publication or M4 waiver. Receiver existence/rent/deficits and application compatibility remain unobserved; future application design is not approved by reserving an ID/seed. Historical selected artifact, stopped/consumed scopes, Buffer/UNKNOWN and possible 5,000-lamport fee remain unchanged. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5/public NOT READY / NO LIVE TRIGGER.**

## Historical/rejected directions

| ID | Status | Direction |
|---|---|---|
| H-001 | HISTORICAL | Native staking as PIV1 V1. It remains a possible future migration option. |
| H-002 | HISTORICAL | Five guardians with 3/5 LST changes and 4/5 major changes. Replaced by six guardians and 4/6 authority. |
| H-003 | HISTORICAL | Fully immutable PIV1 after launch. Replaced by full 4/6 upgrade authority. |
| H-004 | REJECTED | Jupiter/DEX swap as the normal JitoSOL-to-SOL exit path in V1. |
| H-005 | REJECTED | Transferring an existing guardian wallet's private key to a new guardian. |
| H-006 | REJECTED | NFT-based guardian seats for PIV1 V1. |
| H-007 | REJECTED | Paying inactive guardians retroactively. |


### D-063 — CONFIRMED — One exact Source funding-only A qualification; consumed timeout

At 2026-10-27 02:26:06 UTC the founder says **“ok on avance j'autorise”** directly to the completed exact A funding-only card. It authorizes only one `PIV1_SOURCE_FUNDING_QUALIFICATION_20261027_A` attempt with ParentF 508baad8 / ChildC ee399406, fixed official Testnet/genesis, Source 4WK→H2, credit 4,431,889,280 lamports, fee<=10,000/gross<=4,431,899,280, strict H2 PRE 151,301,960→POST 4,583,191,240. Exact expiry 02:56:06 UTC (1793069766), derived once from approval+1800s. One known Source key read/sign/at-most-one original send only through existing original>=40/current/auth/source/durability/real-crypto/bank/once/HOLD/original-only recovery guards; no Loader0/947/ALT/native-profile/deploy/authority/artifact selection/Mainnet/main scope.

Actual one invocation 2026-10-27T02:30:17.713189Z→02:33:17.728659Z exits 124/180.015462519601s at approved process timeout, not platform rejection. Only public attempt.json exists; no funding controller/Source input/auth/signing attempt/private/key/signature/RPC/send/funding was reached. **A is CONSUMED/STOP_HOLD; remaining wall time permits no retry/adoption/renewal/replacement/larger-timeout rerun.** Exact active timeout instruction remains untraced. Static evidence identifies quadratic copying in repeated public Node pin reads. A recipes/grant/namespace remain immutable; a separate B linear-reader preparation is not new live authority and requires its own completed review/exact founder authorization. No economics/control acceptance or M4 waiver; M5 NOT READY. Canonical evidence: `/home/jerem/piv1-pilot-checkpoints/m5-funding-execution-20261027-a/{founder-authorization-exact.json,root-result-audit.json,actual-result-review.json}`; current B card in startup authorization.


### D-064 — CONFIRMED — Exact B funding-only authorization; consumed pre-signer original-lifetime refusal

Founder **“on avance”** directly authorizes the reviewed B request, recorded 2026-10-27 02:54:49 UTC; exact expiry 03:24:49 UTC/1793071489. Scope only `PIV1_SOURCE_FUNDING_QUALIFICATION_20261027_B`, Parent 30a7061f / Child dac40c41, fixed official Testnet/genesis/Source 4WK→H2, credit 4,431,889,280 lamports, fee<=10,000/gross<=4,431,899,280; H2 bank PRE 151,301,960→POST 4,583,191,240 and D-051 shared-Source sufficiency/exact-debit/current/crypto/once/HOLD guards unchanged. No A adoption/startup/native profile/deployment/authority/artifact selection/Mainnet/main extension.

One invocation 02:58:04.888308→02:58:52.210013 UTC exits 1 after 47.321711871773005s, normal refusal not platform rejection. Four HTTP 200 / 16 readonly methods retain only CREATE/PREPARE_FUNDING/public Source input/auth; no child attempt/private/key/signature/funding intent/send/funds. Original lastValid 408633360: sampled remaining 143→89→12 after input durability, below unchanged 40 though valid=true. Generic error omits exact thrown text; retained raw necessarily violates original_lifetime. No per-stage CPU/network/provider attribution or paid-RPC need is proved. **B CONSUMED/STOP_HOLD, regardless remaining wall time; no retry/reentry/hash refresh/resign/resend/renewal/adoption; no signature to recover.** A remains consumed/immutable. No C grant/card; next supported preparation is critical-path attribution/improvement preserving whole original-lifetime guards, not weakened policy. Evidence: `/home/jerem/piv1-pilot-checkpoints/m5-funding-execution-20261027-b/{founder-authorization-exact.json,invocation-result.json,root-result-audit.json}` and independent actual-result-review.json (SHA-256616bebd8fbc4ca953c35fd41f69a347cddf4211d4570866c2b18a4b85e04da99). M4 OPEN_UNWAIVED/M5 NOT_READY remain.


### D-065 — CONFIRMED — One exact C funding-only authorization; consumed original-lifetime refusal

The founder replies **“on avance”** directly to the completed exact C funding-only request; root records 2026-10-27 04:27:50 UTC (05:27:50 Europe/Warsaw), expiry once 04:57:50 UTC/1793077070. Scope only `PIV1_SOURCE_FUNDING_QUALIFICATION_20261027_C`, Parent 48b1357a / Child 81e9d380 / current operator 6939158f, fixed official Testnet/genesis/Source 4WK→H2 credit 4,431,889,280 lamports, Source fee<=10,000/gross<=4,431,899,280, H2 bank PRE 151,301,960→POST 4,583,191,240. Existing known-selector read/sign/at-most-one original send requires all unchanged current>=40/source/auth/durability/realcrypto/once/HOLD/original-only recovery guards. No A/B adoption, startup/native-profile/deploy/authority/artifact selection/Mainnet/main extension.

Actual one invocation 04:30:07.372089→04:30:52.136974 UTC exits 1/44.76488387957215s, normal guard refusal not platform stop; 4 HTTP 200 / 16 readonly, CREATE/PREPARE_FUNDING/public Source input-auth only. Zero 215B/150B original, lastValid 408656774 ; 139→91→26 remaining heights necessarily violate original_lifetime/unchanged 40 before child despite validtrue. Generic stderr records no exact predicate text; later refused account/Clock rows not admitted. Child attempt absent/capture null, no private/key/signature/funding intent/send/funds or signature to recover. **C is CONSUMED/STOP_HOLD regardless wall expiry; no retry/reentry/hash refresh/renewal/resign/resend/adoption or new D/card/grant.** A/B remain consumed/immutable. No per-stage CPU/network/provider/paid-RPC or wholepath qualification is measured; 15s bare prefix did not qualify 44.765s composed parent. Next supported work is actual composed source/auth/durability critical-path timing/reduction before any new live card, preserving all guards. Canonical evidence `/home/jerem/piv1-pilot-checkpoints/m5-funding-execution-20261027-c/{founder-authorization-exact.json,authorized-pre-execution-review.json,invocation-result.json,root-result-audit.json}`; independent actual-result-review and final doc review are referenced by operator m5FundingAttemptCConsumed. M4 OPEN_UNWAIVED/M5 NOT_READY, old artifact/Buffer/UNKNOWN5000/new 4ccc unselected unchanged.


### D-066 — CONFIRMED — Founder-authorized main publication through the public pin-cost checkpoint

2026-10-27, direct founder request to update GitHub main with all completed advances. This authorizes a normal fast-forward from `d20560807450117b95b1f9135bba181e00325775` through the 46 reviewed integration commits ending `4653970016d5e2cfcfd568517175dca872c9eb82`, plus one separately reviewed documentation/publication checkpoint. The range includes D-061 address-only SOL recipients/signer-owned KIF/existing rent protection, candidate startup/control preparation, source-bound host/local-runtime evidence, and historical public observations/consumed funding outcomes. Technical review and Git publication do not imply founder economic acceptance, candidate selection, professional audit, full-project test success or release readiness.

Reuse unchanged scoped gates and independent reviews. Perform bounded publication provenance, secret/generated-file, JSON/diff and hook/CI checks; no new build/runtime/public observation or live operation is required for this publication. Preserve historical failed/expired/stopped evidence, A/B/C consumed scopes, selected historical artifact/Buffer/UNKNOWN5000, unselected changed candidate and protected Task2.3 `3677fee97e3617ee65e2828d222008ba0952bb3e`. The retained public streaming prototype is not integrated, and whole original-lifetime/funding/native/full startup/resources/control qualification remains OPEN. No reentry, retry, grant renewal, signing, spending, deployment, authority transfer, Mainnet action, economic change, M4 waiver or future blanket main authority follows.

README and canonical publication/checkpoint guidance are updated without deleting prior records. Actual final refs, checks and separate review are recorded only after execution in `/home/jerem/piv1-pilot-checkpoints/main-publication-20261027-a/publication.json`. **M4 TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**


### D-067 — CONFIRMED — Exact saved-route funding-only authorization; consumed after signature before durable intent

Founder literal ASCII **“j'autorise”** directly approves the completed exact funding-only card at2026-10-28 16:22:37UTC/1793204557; expiry once16:52:37UTC/1793206357, no renewal. Scope only `PIV1_SOURCE_FUNDING_OPERATIVE_BINDINGS_20261028_A`, fixed saved Quicknode Solana Testnet/genesis `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`, parent `7cab0653737d1f3170062998d2cb7fc8458661c837aaef4615b302092389bebd` / child `bb42790b0543e012072917af2b474d174ad1d51d80afc079de10d51f1788d8fe`, opaque pregrant descriptor SHA `06a89dfc19b1ff841f4f7ca22fd1272a4e21d17ffc35511e60fff46360221e14`. Source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`→H2 `H2AaoG8HZKfNyZzMhDGMB8n9edviyHtJGKpPL3uYpxt4`, credit4,431,889,280lamports, Source fee<=10,000/gross<=4,431,899,280, strict H2 bank151,301,960→4,583,191,240. Exact approved activation at fixed paths and one bounded known-selector Source read/sign/at-most-one original send retain source/auth/current/original>=40/Clock/account/fee/crypto/raw/durability/once/HOLD/original-only recovery. No deployment/startup/native profile/authority/artifact selection/Mainnet/main/economic change/M4 waiver. Approval SHA6f65c526404b95b661df5630d360dc4780c1dbf9111082d3be032a7cfa25fbae/grantc6afa0f0a9a105690451c141b7075065dafb50535b49d1786b9fd1dd392206c0 remain immutable; separate founder-literal-clarification.json corrects only the recorded typographic apostrophe to exact ASCII reply.

Approved source activation occurred; owner0400 inert c9710f56/157b6c1d snapshots stay preserved. One invocation16:25:34.928673→16:26:21.958660UTC exits1/47.029978017s, normal guard refusal, not platform stop/timeout. Real child0/zero stderr produces one exact215B/150B signed Source transfer; independent root pinned public checker and separate reviewer Ed25519 public verification confirm only exact-message Source signing control. FiveHTTP200/21readonly methods show original lastValid409223682, quote5000/validtrue and margins138→92→65→9; final raw9<40 necessarily violates candidate_funding_current_original_lifetime before durable intent. Generic stderr omits exact thrown text; final account/Clock rows are unadmitted. No per-stage/child/network/provider cause or paid-plan remedy is proved.

Journal only CREATE/PREPARE_FUNDING: no durable intent/sendTransaction/transfer/SOL transaction fee/funding result/startup/deployment/authority/Mainnet/main in this invocation. Signed original stays retained never reused/adopted/sent. Original-only recovery requires retained original intent, is inapplicable here and was not called. **Scope CONSUMED/STOP_HOLD regardless remaining expiry; no retry/reentry/newhash/resign/resend/replacement/renewal/adoption or next card/grant now.** Historical A/B/C, old UNKNOWN/possible5,000 and source/artifact selections remain separate/unchanged. Remaining blocker is complete signed-original pre-intent/dispatch lifetime retaining>=40/all guards; funded-v2/bank/native/full947/readiness remain OPEN. This unit saves the reviewed integration checkpoint then stops; unchanged tests/build/source evidence reused, not rerun or patched.

Canonical evidence `/home/jerem/piv1-pilot-checkpoints/m5-saved-funding-operative-bindings-20261028-a/actual-result-root-audit.json` SHA `29f6670da544ce1e14544499660f725eb148d1d8423c5e3a782d61e33a8c13b4`, separate `actual-result-review.json` SHA `70cc028d4093910f68589f0ee26aeb0d4edee9e298c25ef6617e48e25000bf6a`; exact public source/authorization/output pins in operator `m5FundingOperativeAttemptConsumed`. **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**


### D-068 — CONFIRMED — One exact instrumented funding authorization; consumed lifetime HOLD after signature

The founder explicitly states, directly to the completed exact card:

> J’autorise la fiche c98109d : un seul essai de financement Testnet de 4,431889280 SOL vers H2, frais ≤ 0,000010 SOL, sans déploiement.
>
> SI BESOIN TU PEUX MEME UTILISER PLUS DE SOL.

The approved card is `c98109dd2bfb1c4baabc039b404683cdee6985bc`, card SHA `7883b74933135440ca8c42e95a885644b0ca1795bb855162517cc0e7b2ed7120`; trusted approval2026-10-28 18:13:30UTC/1793211210, expiry once18:43:30UTC/1793213010, no renewal. Exact scope `PIV1_SOURCE_FUNDING_CURRENT_SOURCE_OBSERVED_20261028_A`, fixed saved Testnet/genesis `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`, Source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`→H2 `H2AaoG8HZKfNyZzMhDGMB8n9edviyHtJGKpPL3uYpxt4`; credit4,431,889,280/fee<=10,000/gross<=4,431,899,280lamports, H2 bank151,301,960→4,583,191,240. The extra-SOL sentence is preserved but unused; no cap widening/additional funding selected. Only exact fixed-path activation9e50/18d2, one bounded known Source read/sign/at-most-one original send under unchanged source/auth/current/original>=40/crypto/Clock/account/fee/durability/once/HOLD controls and applicable original-intent-only readonly recovery. No deployment/startup/authority/artifact selection/Mainnet/main/economic change/M4 waiver. Inert33fa/3cd copies preserved; active approved files remain0400.

One invocation18:18:10.442611→18:18:52.475891UTC exits1/42.033299734s, normal controlled guard refusal, not timeout/platform stop. Child0/complete/zero stderr produces new215B/150B signature; parent crypto and independent public Ed25519/message/lineage review confirm exact-new-message Source signing control only. FiveHTTP200/21readonly methods retain original last409253595, quote5000/validtrue, margins139→96→71→19. Exact `OPERATOR_STOP/candidate_funding_current_original_lifetime` occurs before durable intent; final account/Clock rows unadmitted. Only CREATE/PREPARE_FUNDING: no intent/send/transfer/SOL transaction fee/result/startup/deployment/authority/Mainnet/main. No intent makes recovery inapplicable; none called. **Scope CONSUMED regardless remaining expiry: no retry/reentry/newhash/resign/resend/renewal/replacement/adoption/extra SOL/new card/grant.** New signed original retained never adopted/reused/sent; D-067/oldUNKNOWN5000 remain separate.

Actual150 untruncated events measure29 source/auth guard spans21.761011847s,49 authorization spans12.256169760s,5 callbacks4.054606600s and whole child subprocess2.815210452s, inclusive/nested/nonadditive, not pure provider/CPU costs. They identify concrete local fresh-source/auth workload for the next bounded correction retaining every check, not causal47→42 savings or sufficient future>=40/full-lifetime proof. Production/tests unchanged;6/15/18 gates reused, not rerun. Canonical root audit `/home/jerem/piv1-pilot-checkpoints/m5-current-source-funding-preparation-20261028-a/binding-preparation-20261028-a/actual-result-root-audit.json` SHA `3d011fc0a25b736b826d1ef4e06db97526299534582a7a7e860e7a63952d376a`; separate `actual-result-review.json` SHA `64e09bf38e7434ddc1b6ef13118429aaae1cf3f16232f1667539a8e805588cf1`. Exact source/approval/grant/public evidence in operator `m5CurrentSourceFundingAttemptConsumed`. **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**


### D-069 — CONFIRMED — One exact composed funding approval; consumed34<40 before durable intent

The founder directly approves the completed exact card433b8ce7d8160dc27307785eead141da8bc61eea, cardSHA `b0dbcf0b2f14b2424d3634049f9e21ecb18b3d8f37ecdf3e1e089b667cf6e6a0`. Trusted public approval record literal `j'autorise`, SHA `79975bbded608ceb485270ffce12b61588edc4e7b5964ab29a2104af136bc6c1`, observed2026-10-28 19:11:52UTC/1793214712, once expiry19:41:52UTC/1793216512; grantSHA `69e618d34e80b75e5390d6ae7e535b1a1b54cfc98e0017fefcf19ec01902cfeb`. Scope only `PIV1_SOURCE_FUNDING_COMPOSED_QUALIFICATION_20261028_A`, Testnet genesis `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`, Source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`→H2 `H2AaoG8HZKfNyZzMhDGMB8n9edviyHtJGKpPL3uYpxt4`, exact4,431,889,280credit/10,000maxfee/4,431,899,280maxgross lamports. Exact published activation472b/563c, one knownSource read/sign, at-most-one original send and applicable bounded original-intent-only readonly recovery under all existing guards. No deployment/artifact selection/authority/Mainnet/main/economic change/M4 waiver. Owner0400 active files and inert5643/e652 copies preserved.

ONE invocation19:14:16.277513→19:14:55.032230UTC exits1/38.754723717s normally, no platform stop/timeout. Child0/complete/zero stderr produces new215B/150B signature; parent real crypto and independent public Ed25519/lineage review confirm exact-new-message Source signing control only. FiveHTTP200/21readonly methods retain last409268563, fee5000/validtrue, margins139/100/80/34. Controlled `OPERATOR_STOP/candidate_funding_current_original_lifetime` fails34<40 before durable intent, final account/Clock rows unadmitted. Only CREATE/PREPARE_FUNDING: no intent/send/transfer/SOL transaction fee/result/startup/deployment/authority/Mainnet/main. Without original durable intent recovery is inapplicable; none invoked. **Scope consumed regardless expiry; signature retained never reused/adopted/sent; no retry/reentry/renewal/hash refresh/resign/resend/replacement/rebinding/new card/grant now.** D-067/D-068 and oldUNKNOWN5000 remain separate/unchanged.

150untruncated events measure29source/auth spans16.219744399s,49authorization12.921601204s,5callbacks4.343568396s and wholechild2.947097438s, inclusive/overlapping/nonadditive. Some authorization nests in guards/callbacks and others are direct; do not imply all49 inside29 or add/subtract as CPU/provider costs.38.755s/final34 versus prior42.033s/final19 is descriptive across different attempts, not causal isolated savings or future>=40 guarantee. Remaining substantive blocker is outer fresh-source/auth workload with every guard retained; full preintent/postcommit/dispatch/result/funded-v2/native/full947 remains OPEN. Production/tests unchanged;20HOST/6AST evidence reused, not rerun. Save reviewed integration and STOP; no unchanged live retry/approval request.

Public actual evidence `/home/jerem/piv1-pilot-checkpoints/m5-current-source-composed-funding-qualification-20261028-a/binding-preparation-20261028-a/actual-result-root-audit.json` SHA `93fc7bf22bec043346cc4a7d60a22bd52e74ac4cc395141f1339aababb50f32f`; independent `actual-result-review.json` SHA `de310ea9badfb69d6cba55cd0b283fc4f143a2554768da1a2c05bd4c6ab82bb9`. Exact pins/receipts in operator `m5ComposedFundingAttemptConsumed`. **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**


### D-070 — CONFIRMED — Exact outer-guard funding approval; one transfer finalized and scope consumed

Direct ASCII founder reply `j'autorise` approves card0fdab7cacdefb11f17ef5a5ce3450fe541b52247/cardSHA `20f1af9aa0aee659d2a6f574c45f47ddbfe1926895bb1eb925f484f8dbc78c3a`. Trusted2026-10-28 20:22:26UTC/1793218946, once expiry20:52:26UTC/1793220746. ApprovalSHA `d30e22931e779972e665829fdd8b6d6e7a220df45dc194e76ed6cd15302a143c`; grantSHA `43df0784ddba557f1eafddc5d61de51012fb16d2af8f0a7ef23d41d6aa02be3e`. Scope `PIV1_SOURCE_FUNDING_OUTER_GUARD_20261028_A`, Testnet genesis `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`, Source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`→H2 `H2AaoG8HZKfNyZzMhDGMB8n9edviyHtJGKpPL3uYpxt4`, credit4,431,889,280/fee<=10,000/gross<=4,431,899,280. Exact activation262d/19fa/one known-key read/sign/originalsend under all existing source/auth/crypto/current40/durability/once/HOLD guards; no deployment/artifact selection/authority/Mainnet/main/economic change/M4 waiver.0400 active files and inert171ff/19fe copies preserved.

ONE invocation20:24:26.287396→20:25:22.039210UTC exits0/55.751797852s. Root-attested saved TLS/10HTTP200/31methods and independent public Ed25519/unsigned-child-intent-send-finalized lineage/atomic raw banks confirm one maxRetries0original System transfer, finalized457836664/errnull. Credit4,431,889,280/fee5,000/gross4,431,894,280; Source238,763,968,087→234,332,073,807/H2151,301,960→4,583,191,240, postClock457836690/time1793219108. Operational external Testnet SOL is not principal/yield. Original last409287165/fresh145/117/108/72/40 qualify only this funding signer/preintent/postcommit/send/result path. Four records CREATE/PREPARE_FUNDING/FUNDING_INTENT/FUNDING_RESULT, startupCursor0/liveReadyfalse; generic supplied/offline-injected/NOT_ADMITTED labels/false admission flags remain unchanged, separate from actual confirmation.

**CONSUMED_FINALIZED regardless expiry:** original never reused/adopted/sent again; no retry/reentry/renewal/hash refresh/resign/resend/replacement/automatic startup. No separate --recover-original invoked; nested recovery is same-call result collection.243complete/untruncated events (51sourceauth/81auth/10callbacks) overlap;55.75s complete-result timing is no causal savings against failed38.75s preintent. Child-maxRSS807,580KiB is not simultaneous group peak; future/native/full947/lifetime/resources/readiness remain OPEN. Initial overbroad reviewer inspection displayed already-sent public wire/opaque origin commitment before scalar whitelist; no credential/key/token/URL/private-file access/disclosure, payload/values omitted canonically. D-067–D-069/oldUNKNOWN5000/AU10of949 unchanged. Next bounded actual-funded handoff/funded-v2/six-native/full947 preparation needs its own reviewed scope and separate exact authority before live continuation; no silent old-journal resume. Production/tests unchanged;8AST/20HOST/6AST evidence reused at scope, not rerun. Save reviewed integration and STOP.

Public scalar audit `/home/jerem/piv1-pilot-checkpoints/m5-outer-authorization-source-guards-20261028-a/binding-preparation-20261028-a/actual-result-root-audit.json` SHA `1a725d22bb1a48ed4297eace099e44e094655d416b71c0572c039c453a7348dd`; independent `actual-result-review.json` SHA `2d00e595026b55c0d465371ad1dd3f750b3e8cfc65bd2e182186de3a348069a0`. Exact signature/source/receipt pins: operator `m5OuterGuardFundingAttemptFinalized`. **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**


### D-071 — CONFIRMED — Exact G0/H2 signing-only qualification; consumed before native

Founder directly states: “J’autorise l’unique essai de signature sans envoi du paquet fa0966f6 avec G0 et H2, sans transfert ni déploiement. On avance.” This approves only completed packageSHA`fa0966f640ed0e90a0ba38454a7b079dc1c851c5a2ccdfa3a27c24355eb4762f` at integration58b55e3975eba6f7c08ca5f973408e34be745b16, scope`PIV1_NATIVE_SIGNONLY_20261029_A`, Testnet/genesis`4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`. G0`BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT` and H2`H2AaoG8HZKfNyZzMhDGMB8n9edviyHtJGKpPL3uYpxt4`, one backend invocation/two signatures at most, sevenHTTP/31readonly at most, literal no-submit. Contingent phase0buffer/rent4,533,986,360/fee10,000lamport message effects never authorized for submission; actual on-chain costs0. No Source key/new keys/profile/artifact deployment selection/governance/authority/Mainnet/main/M4 waiver.

Trusted first preflight01:11:10UTC/1793236270 fixes approval expiry01:41:10UTC/1793238070 exactly+1800s; approvalSHA`5c91103c22eb7cd990414656bbefdb4ed3b3e858404c016de810dc8b489160ba`; grantSHA`d49572dd6c42d3b839156b1de9c0bd7f5a395c01bb26e99810748f746f49c7a3`. Only reviewed7a965projection activated; inertb691/older drafts unchanged. One invocation01:12:21.951463→01:13:00.061975UTC exits1/38.110515065s, controlled Stop before native, not timeout/platform stop. Original last409363846; preparationreserve145→first current31<40, fee10,000/validtrue. Stop reason is reconstructed from retained source-bound values; direct reason string was not persisted.3HTTP200/11readonly, native reservations0/no backend/no actual profile/key content or signatures. Exactly CREATE_HANDOFF/PREPARE_PHASE, no sign record/intent/send/debit/deployment/authority. No recovery applicable. Peak448704512B/free18170425344B.

**CONSUMED irrespective TTL:** preserve active/inert/approval/grant/once/unsigned preparation/raw captures; no retry/reentry/renewal/rebinding/adoption/future submission. Source/tests unchanged; preparation review and24 targeted passes reused, not rerun. Measured23.608096646s preparation-response→current-request interval identifies local presign work as next concrete blocker; source attribution OPEN. Fix without weakening40/source/auth/Clock/account/fee/crypto/durability/once/HOLD, then prepare a distinct independently reviewed exact package; no live authority inherited. Root public audit`/home/jerem/piv1-pilot-checkpoints/m5-native-signonly-preparation-20261029-a/signonly-result.public.json`SHA`16880dad1bdee9df9305570387d46e5ff2103ff976d9a3c8b9e8dc3d05df83c5`; result/final review and all bindings in operator`m5NativeSignOnlyAttemptConsumed`. Publish reviewed integration outcome and STOP. **M4 OPEN_UNWAIVED; M5 NOT READY / NO LIVE TRIGGER.**

### D-072 — CONFIRMED — Bounded simpler Buffer preparation; no new live authority

Founder asks whether the deployment tool can be avoided and then states: “oui on fait ca fait qq'ch de simple stp”. This authorizes ordinary technical simplification/preparation under D-026/D-052, not signing, submission, funds, deployment, governance or authority changes. Evaluate pinned official tools without silently replacing the accepted atomic bootstrap, exact messages or original-only durable recovery. Keep all accepted economics/security requirements and M4 OPEN_UNWAIVED.

Selected bounded implementation: one private locked Buffer phase0..934, full original governed replay before blockhash capture; then an operation-local immutable prefix/state derived solely by that replay. Fresh exact raw/sidecar/identity/source/external-anchor checks bind every boundary, and the unchanged phase reducer checks only each new record prospectively and again after exact durable readback before advancing the private prefix. No persisted/caller-supplied/global validity proof, mutable state alias, automatic retry/loop/bootstrap entry or fresh admission-check cache. Fresh authorization, crypto, Clock/account/fee/original lifetime, at-most-once intent and UNKNOWN/HOLD/original-only recovery remain. Reopening uses the unchanged full replay. Existing default APIs/journal format, production program/ELF and bootstrap/Squads remain unchanged.

This offline component and its separately reviewed9 targeted passes/mock phase0 measurement do not qualify actual native signing, current lifetime, write/full934/full947 feasibility or release readiness. All D-071/older scopes and historical failures stay consumed/immutable; no old binding is renewed. Canonical result/evidence: pilot checkpoint and operator`m5SimpleBufferPhase`. A distinct completed reviewed package plus exact separate founder authorization is required before any new live operation.

### D-073 — CONFIRMED — One exact Buffer-create trial; consumed after native before intent

Founder directly states “ok j'autorise” after the complete exact package`7d935649bf32ffbd79d5a0b4978d48e7bd8d1e11f88888bac027a17dc4e471d4` card at integration9a6484038faaadb9ad10db5c0047ec62a7a485e9. Scope only`PIV1_BUFFER_CREATE_TRIAL_20261029_A`, Testnet/genesis`4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`, G0`BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT` fee<=10000lamports including possible failed transaction, H2`H2AaoG8HZKfNyZzMhDGMB8n9edviyHtJGKpPL3uYpxt4` rent4533986360lamports to seeded Buffer`2hhJ8ZgoL8Xk4uXfH9uQ97wsDxfmT4qSHRGj67c3zrUo` under initial G0 authority. At most one existing native invocation/two signatures and one original send; no Write/bootstrap/Program deployment/authority transfer/close/Source funding/Mainnet/main/artifact deployment selection/economic change/M4 waiver. Trusted02:58:02UTC/1793242682 fixes expiry03:28:02UTC/1793244482 once, no renewal. ApprovalSHA`5021e31ed72d6ada5637f38dbc8cd95a6412de47e14bc187be034f1f883e83f4`, grantSHA`c099d44b457141412311df07f055b3a979f476b32f9f41323324bcf6ee6d9fa0`, active sole-literal77dd projection exactly as reviewed.

One invocation03:00:30.106271→03:01:11.003144UTC exits1/40.896931147s normally on recorded`candidate_current_original_lifetime` after native, not platform/resource timeout.5HTTP200/21readonly, original last409392592/reserves146/103/63/34<40, fee10000/validtrue. Native873B/1.616698449s and root network-denied exact-message/request/phase/Ed25519 verification establish two valid G0/H2 signatures only; parent original-response admission is not reached. Three records CREATE_HANDOFF/PREPARE_PHASE/SIGN_PHASE_ATTEMPT; no PHASE_INTENT/controller pending original/send/result/Buffer/fee/rent/deployment/authority. Signed output remains owner0600 outsideGit/chat and is never reused/adopted/sent. No intent/send means recovery inapplicable; none called.

CONSUMED regardless approvalTTL: preserve active/inert/approval/grant/once/records/raw captures unchanged; no retry/reentry/renew/rebind/refresh/resign/resend/adoption. Peak705245184B/free18095501312B, no resource stop. Source/tests/ELF/dependencies unchanged; prior9tests/preparation reviews reused. Current local timing gaps identify the next substantive blocker without weakening any source/auth/Clock/account/fee/crypto/original40/once/durability/HOLD rule; full lifetime/intent/dispatch/full947/readiness remain OPEN. No new live proposal now; publish reviewed outcome and STOP. Evidence: pilot checkpoint and operator`m5LimitedBufferTrialAttemptConsumed`; D-071/all old scopes/M4 OPEN_UNWAIVED unchanged.

### D-074 — CONFIRMED — Standing Testnet convergence and deployment mandate

Founder directly states “on avance j'autorise tout jusqu'a ce que tu l'upload sur le tesnet !”. This broadens the previous one-trial permission to necessary technical corrections and the reviewed Testnet signing, funding, binary upload and deployment through the prescribed atomic bootstrap/Squads handover under the accepted PIV1 requirements (current catalogue phase935). Do not ask again for routine technical choices or commands already within this mandate. Standalone post-deployment receiver-prefunding, initializer and heartbeat execution (phases936..946) are not newly authorized by this wording; their preparation may continue. Final founder functional acceptance remains separate.

Before each new operational scope, complete and independently review its exact source/artifact provenance, Testnet genesis, existing dedicated identities/recipients/authorities, message sequence, fresh account/Clock/original-lifetime checks, bounded fees/rents/funding and resource limits, at-most-once intent and stop/recovery rules. Record the exact executable package and its binding to this standing mandate before execution. This is no authority for unreviewed/unbounded operations, requirement weakening or unexplained destination/cluster changes. Use the accepted canonical bootstrap/governance sequence, including its disclosed temporary G0 step and intended atomic Squads handover; no unrelated authority transfer is included. Do not select Mainnet, change economics/state/governance, publish main or waive M4 OPEN_UNWAIVED. Any genuinely missing economic/governance/security decision still belongs to the founder.

D-073 and all older signed originals, approvals, grants, once records, failures and STOP expectations remain immutable and consumed. Never renew/rebind/replay/adopt/resign/resend those scopes. Future reviewed operations need distinct exact bindings and bounded execution rights under D-074, not retroactive old-grant enlargement or automatic duplicate submission. Keep source/auth/crypto/Clock/account/fee/original40/durability/HOLD protections and original-signature-only recovery. No security/platform restriction circumvention or real-value movement is authorized. The immediate technical dependency is reducing the measured local hot path without another unchanged trial; reuse applicable evidence and keep work bounded.

### D-075 — CONFIRMED — Testnet Buffer closed-history audit timing

The founder directly replies “j'autorise” to the exact narrow security question after the reviewed integration checkpoint`c7349ccc85b34c377540ad310f32bd36fc646381`, then asks whether PIV1 is already on Testnet or ready to deploy. This confirms only the closed-history timing proposal recorded in`PIV1_TESTNET_STARTUP_RELEASE_PLAN.md` at that commit (SHA`429ea6af54dc6f9912088462f707fe147eeadeb05a86bd8e179dc3c8da99f2ec`). Actual status at approval remains NOT DEPLOYED / M5 NOT READY; the policy is not yet implemented or validated.

Only successfully finalized prior Testnet Buffer phase sidecars (phases0..934) may use an operation-owned immutable proof of their fully audited exact canonical record/reference commitments and prior state during the next original window. Fully audit that closed history BEFORE EACH new original capture and again BEFORE committing/exposing its finalized RESULT/cursor. The founder accepts the precise tradeoff: old closed-file corruption introduced during a current callback can be detected AFTER current native signing or original sending, rather than blocking that effect beforehand. Later HOLD cannot undo an already performed signature/send. Do not claim equivalent preeffect historical-disk detection.

Every CURRENT phase sidecar and the entire raw journal chain, independent funding anchor/parent, lock/directory/source/runtime/semantic-input commitments remain fresh at existing sensitive boundaries. Preserve exact per-phase messages and required signer sets (phase0 G0/H2; canonical Write set), fresh nonhistorical authorization/expiry, Clock/accounts/fee/original>=40, exact signature verification, durable at-most-once reservation/intent, UNKNOWN/HOLD and original-signature-only recovery. Full audit failure blocks RESULT/cursor exposure and dependent phases; retain original/intent/raw evidence, never repair/rewrite/adopt/refresh/resign/resend. Reopening performs the original full replay; no caller-provided/persisted/global/cross-operation validity proof or stat shortcut.

This authorizes the bounded implementation, tests and independent review of that exact policy within the technical mandate, without routine reapproval. It is not a completed live package, deployment readiness or a new live trigger. D-074 standing authority remains through the prescribed atomic bootstrap/Squads handover935, which D-075 does not redesign or include in the closed-history exception. Standalone936receiver-prefund/937..945initializer/946heartbeat, Mainnet/main, economics/governance/custody changes, unrelated authority transfers, M4 waiver and old consumed-scope renewal remain outside this decision. Complete exact source/artifact/state/cost/resource/signing/confirmation/recovery review and D-074 binding before live execution. Canonical implementation/evidence status belongs in the pilot checkpoint and M5 register.


### D-076 — CONFIRMED — Dedicated two-operation Testnet static-verification timing

On 2026-10-29 the founder explicitly applies `PIV1_TESTNET_BREAK_THE_LAUNCHER_LOOP.md` (SHA256 `d6f880b3e295122c70938066d793932baab13adaa9fe9eb467b47350bfe7241d`) to the stopped pilot and states that it authorizes its limited static-verification timing change. The exact directive is retained at `/home/jerem/piv1-pilot-checkpoints/m5-dedicated-two-operation-20261029-a/founder-directive.md`. Deliver one genuinely dedicated path for the accepted loader Buffer creation/initialization and its first approved 956-byte Write, confirmation and exact readback; do not preserve generic947 orchestration merely for implementation equivalence.

For ONLY these two disposable-Testnet operations, completely verify relevant artifact/source/runtime pins, exact templates, retained history and authority bindings BEFORE EACH fresh original blockhash. Execute verified code with immutable operation-owned static inputs, then audit those inputs/history again at the terminal boundary BEFORE clean success or progression. An old static-file alteration may therefore be detected after the current native/send effect. The founder accepts that timing tradeoff; it is not protection against a privileged compromised host. This narrowly supersedes identical static-check frequency, generic journal reducers, helper loading structure, intermediate state formats and exact local error order, including conflicting earlier D-075 implementation constraints. No static or closed-history proof may cache dynamic account/authorization/lifetime results.

Keep the official Testnet/genesis, selected ELF/hash, existing identities/signers/payers/Buffer authority, exact payload/dependencies, rent/fee ceilings and historical UNKNOWN/HOLD accounting. Fresh relevant accounts/owner/authority/balances/rent/fees/Clock/authorization and the original >=40 remaining BLOCK HEIGHTS immediately before signing and sending remain mandatory; retain accepted finalized/context policy. Bind exact signed messages and durably persist original identity/signature/SEND_INTENT before submission; uncertain current persistence forbids sending. One original submission, bounded same-signature status observation, exact finalized transaction/poststate/readback and UNKNOWN/HOLD/no dependent operation remain. Consumed scopes and stopped M4 evidence stay unchanged.

After targeted tests, measured stage timing with explicit mock/public limits, and independent review of the genuinely separate hot path and exact new package, conduct ONE bounded trial if existing D-074 covers it. D-076 changes only this local verification policy; it does not enlarge D-074 financial/identity/governance scope. No automatic whole upload, bootstrap, standalone initializer, later economic operation, Mainnet/main publication, new identity/key or old-packet renewal follows. If the revised route still exhausts its lifetime, stop after that trial and report the demonstrated cause before any materially different correction. M4 remains TECHNICALLY INCOMPLETE / OPEN_UNWAIVED; implementation evidence and current M5 status belong in the existing checkpoint/register.

### D-077 — CONFIRMED — Bounded retirement of provably unsent expired Testnet upload originals

On2026-10-29 the founder answers **“Autoriser cette exception bornée”** to the exact security question referencing the authorization card at integration`a254719b637c42cafda030b383042a11fee8f9ce`, lines5..23. The accepted card SHA256 is`4cc225d5f1675f34ec6d1d3730756d20582e5bd5baadc6fb48a3f89f7658db3b`, frozen at`/home/jerem/piv1-pilot-checkpoints/m5-unsent-retirement-upload-20261029-a/accepted-authorization-card-at-a254719.md`. Trusted question/answer and exact bounds are recorded in`founder-approval.public.json`, SHA`4923c8fb95b5898d2361cdc76e2def575c362ca19cf60ed03828c98dd6136e1c`. This resolves only the pending/HOLD disposition boundary described below; D-074 remains the standing operational mandate, subject to a distinct completed independently reviewed implementation/package before effects.

For ONLY the existing Testnet Buffer's remaining ELF upload at offsets67876..892352, a normal fully retained source-bound lifetime refusal may retire a conclusively unsent signed original after proof that NO send callback was entered. Complete exact native result/signatures/original/SEND_INTENT, raw journal and independent anchor, callback counts and trusted normal worker process exit are required. A source-bound wrapper must attest that actual normal exit before retirement; an in-process return alone is insufficient. Healthy Writes remain in one worker process. Platform/resource stops, possible transport invocation, partial response, durability loss, corrupted evidence, incomplete native/intent or uncertain callback entry retain ordinary UNKNOWN/HOLD and never authorize replacement. This is not permission to repair/reopen/rebind/resend a consumed packet or infer non-inclusion from absent RPC history.

Before a fresh original for still-unwritten bytes, verify the exact retired original is now expired using finalized height beyond its last-valid height AND false hash validity; freshly verify full existing Buffer/authority/accepted ELF prefix and untouched suffix, exact G0/H2 balances/Clock, absent Program/Data and unchanged source/authority/funding. Current bytes/expiry do not prove original finality or zero fees: null/missing receipt remains UNKNOWN, with each possible5000lamports reserved. Keep the old phase72 scope/packet/HOLD/rights and its5000reserve, plus historical AU UNKNOWN/5000, immutable and separate. The existing normal phase72 no-dispatch proof and separately observed expiry may bind the initial retirement bridge; no old journal/result/cursor or grant is adopted or renewed.

Permit one DISTINCT reviewed coherent remaining-upload scope with at most863 sends,933 native attempts,70 further proven-unsent retirements,4315000lamports actual send-fee cap and4665000lamports conservative new reservations, plus old phase72/AU5000+5000. Same accepted ELF/identities/G0 authority/messages; no rent/funding/new keys/recipients/authority change. Caps8h/8GiB evidence/2GiB free/2.5GiB RSS+swap and no automatic grant renewal remain. The approved deterministic retirement rule can be exercised under the independently reviewed package without a new development task, reviewer or founder approval for every Write/retirement.

Preserve fresh exact source/runtime/authorization/current/Clock/account/fee/original40-height/1s and durable-original/signature/at-most-once/confirmation/full-readback guards. Durably record each new retirement and its exact proof before another original; full semantic replay on reopen. D-075 deferral remains restricted to successfully FINALIZED historical sidecars: every retired/unsent/unfinalized sidecar stays fresh at all sensitive callback/durability admissions even after its logical Write later finalizes. D-076 remains restricted to its completed two-operation client. Full Buffer equality is the upload endpoint; phase935 deployment/atomic Squads handover still requires its own exact D-074 package, without D-075/D-076 exceptions. No bootstrap redesign, standalone936..946, Mainnet/main, economic/governance change, M4 waiver or consumed-scope renewal follows.

### D-078 — CONFIRMED — Normal before-send freshness refusal extension within original remaining-upload bounds

On2026-10-29 the founder answers **“Autoriser cette extension bornée”** to the exact question referencing the OPEN card at integration`a59b26a8dfb54a9cb337b4bb87e7ad502cd4af08`, authorization line5. Full accepted card SHA`0a3e58b926eb476ce9e035c02bd9878f581a4973269ede24c2024032b64e8748` is frozen at`/home/jerem/piv1-pilot-checkpoints/m5-freshness-upload-continuation-20261029-a/accepted-authorization-card-at-a59b26a.md`; trusted question/answer is`founder-approval.public.json`, SHA`d4be24d470593ab39e45e323545e70af69d8b69f25f19d8d426bbc7b26076ea2`. This extends only the exact D-077 security disposition described here; D-074 remains standing operational authority. Independent targeted implementation/package review precedes effects.

In addition to normal before-send original-lifetime refusal, permit ONLY normal before-send `fresh_sample_aged_hold`, with complete unchanged source/native/signatures/original/SEND_INTENT/raw journal/anchor/callback proof and trusted actual normal process EXIT proving NO send callback entry. Other account/fee/authority/source/durability failures, platform/resource stop, incomplete native/intent, transport invocation/partial response or unknown callback entry remain terminal UNKNOWN/HOLD. No effect may use an aged sample. At most TWO additional fully guarded fresh read-only batches TOTAL per original, across before-sign/before-send, may re-admit the SAME still-valid original within unchanged120sphase/15HTTP caps. They do not sign again, renew lifetime or cache dynamic results. Original>=40 and sample<=1s remain strict immediately before native/send.

A DISTINCT reviewed scope may bridge the exact stopped phase76/physical5 from its retained raw complete native/intent,5native/4send/noSend counters, source-bound normal worker/parent exit1 and independent actual review. Do not fabricate its absent D-077 typed receipt, reopen/adopt/renew old Store/cursor/result/grant/HOLD or send/rebind that old packet. Before a new original, freshly verify exact hash expiry(finalized height>409656957 AND falsevalidity), whole existing Buffer/ELF prefix71700/untouched suffix820652, loader owner/G0 authority/rent, G0999540000/H249204880/Clock, absent Program/Data and unchanged source/funding/authority. Missing original-specific evidence remains UNKNOWN; preserve phase76/oldphase72/AU possible5000+5000+5000 separately.

Cumulative original D-077+new-scope ceilings stay863actualsends/933native/70eligible unsent retirements, counting phase76 as the first against that last allowance. Five native/four sends already consumed: new scope76..934 permits at most859sends/928native/69further eligible retirements, actualsendfee4295000/newconservativereservations4640000 plus old15000. Fresh exact balances/quotes must preserve994885000 conservative G0floor. Retired/unfinalized sidecars stay fresh at every sensitive boundary forever; D-075 defers only successfully finalized historical sidecars. Preserve actual normal exit, current source/raw/anchor/signature/authorization/Clock/account/fee/durable-original/at-most-once/confirmation/full-readback/HOLD rules.

Preserve ORIGINAL absolute expiry2026-10-30T03:37:14UTC(1793331434), aggregate8GiBevidence/2GiBfree/2.5GiBRSS+swap: no new8h or automatic renewal, no rent/funding/new keys/identities/recipients/economics/authority change. One coherent correction/package uses existing dedicated infrastructure/evidence, without per-Write development/approval, generic launcher rebuild or unchanged test reruns. Full byte-equal892352Buffer is the endpoint before935. D-076 remains limited to its completed two operations. Bootstrap/atomicSquads935 requires its own exact D-074 review with no D-075/D-076/D-077/D-078 timing exception; no936+/Mainnet/main/M4 waiver follows. All old consumed scopes/packets/HOLDs remain immutable. No new actual signature/submission occurs merely from this policy acceptance.


### D-079 — CONFIRMED — Remaining-upload Node-content audit timing and fixed successor expiry

On2026-10-30 the founder answers **“Autoriser cette proposition bornée”** to the exact question referencing `/home/jerem/piv1-pilot-checkpoints/m5-freshness-upload-closure-20261030-a/remaining-node-audit-policy.proposal.md`, line5, SHA256`2114870918d502548e3845b68de885c5f80b440ee6a7e8d2a496f3e42579810f`. The trusted answer is retained in `founder-node-policy-approval.public.json`, SHA`60b943da6b60841be23cab28958b6ec17b2db54e35673f04f56e5b1ccb654327`. The complete exact proposal remains binding. D-074 supplies standing operational authority; policy approval alone grants no live readiness or new execution rights.

For ONLY the existing accepted Testnet Buffer's remaining loader Writes through934/892352bytes, fully verify the pinned125989464-byte Node executable BEFORE EACH original and at terminal admission AFTER durable FINALIZED/anchor but BEFORE cursor/result/progression. Private immutable operation-owned Node identity may support intermediate exact path/dev/ino/uid/gid/mode/nlink/size/mtime/ctime checks without another content hash. This is explicitly weaker intermediate byte freshness: alteration may be detected AFTER signature or send; later HOLD cannot undo an effect. No persisted/global/caller/cross-operation proof. Every other selected source/dependency/ELF/template/authority/funding/raw/current/retired/unfinalized input retains its approved freshness. D-075 selected finalized-history full audits remain before EACH original and terminal admission. Strict1second/40height, fresh accounts/Clock/fees/auth, durable original/intent, one original send, exact confirmation/readback, UNKNOWN/HOLD and the exact D-077/D-078 proven-unsent normal-worker-exit/expiry rules remain unchanged, including two additional read-only batches per SAME original/120seconds/15HTTP.

ONE distinct independently reviewed D-074/D-079 scope may start only AFTER the original D-078 built-in clean pause and independent raw/source/actual-worker-exit closure. Derive consumed counts from selected original raw journal/anchor/native/send/retirement proof; do not adopt an old cursor/result or opaque completion certificate. Preserve every old grant/original/HOLD/reserve; uncertain/HOLD termination gives no bypass. A source-bound normal worker wait and fully closed operation may establish this boundary while parent OS/outer wait remains explicitly UNKNOWN; no absent receipt is fabricated. Fresh whole Buffer/accepted prefix/untouched suffix, exact loader/G0 authority/rent, G0/H2 balances/Clock, absent Program/Data and unchanged identity/funding/source are mandatory. Old successful transport payloads may remain retained archives outside the successor semantic lineage only when no authority/content/spend/count claim depends on them; every selected proof stays fresh according to its approved timing.

Preserve cumulative D-077+D-078+successor ceilings863sends/933native/70eligibleunsent,4315000actualsendfees/4665000newconservativereservations plus separate oldphase72/AU10000. E phase76 already consumes one unsent allowance and its5000 remains separately UNKNOWN. Count all actual consumption and preserve994885000G0floor with fresh quotes/balances. The successor's absolute expiry is **2026-10-30T06:37:14UTC(1793342234)**; originalD-078 expiry03:37:14/1793331434 remains unchanged/consumed, with no new8h or automatic renewal. Aggregate E/N/successor evidence including auxiliaries<=8GiB, free>=2GiB and ownedRSS+swap<=2.5GiB remain.

Before effects: smallest coherent dedicated implementation, proportionate changed-behavior tests, ONE representative real-full-guard/mock-effect timing with explicit limits, exact finite source/artifact/current-state/count/financial/resource/authority package and independent readiness review; then fresh distinct rights bound to D-074/D-079. Full byte-for-byte892352Buffer plus independently reviewed originals/fees is the endpoint before935. D-076 is not expanded. Phase935 deployment/atomic Squads handover requires its own exact D-074 review and receives NONE of this timing exception. No new key/profile-role/funding/rent/recipient/authority/economics, standalone936+, Mainnet/main, M4 waiver or consumed-grant renewal follows.


### D-080 — CONFIRMED — Original873 bridge and one coherent remaining62 upload scope

On2026-10-30 the founder answers **“Autoriser cette exception bornée”** to the exact question referring to authorization card line5 at integration`8ebbfe869452b1cc4ad909e4a975aba9c5c479da`. The full accepted card is frozen at `/home/jerem/piv1-pilot-checkpoints/m5-original873-readonly-recovery-20261030-a/accepted-authorization-card-at-8ebbfe8.md`, SHA`4d1d274309e2d30b924ab780954acbfa2bc71fc0294422295a8b221a7989e438`; exact approved blockSHA`a56708bc9d024e0c7a1b9ee262eb2e620c28c459345ab2782acae6b66c3ce9c7`. The complete card is binding. Trusted direct human question/answer is `founder-D080-approval.public.json`, SHA`3e349a0455484757aa2afe7da803b565a89052e1a6112184138ac6fb0ec1aa03`. D074 remains standing operational authority; acceptance alone creates no grant, implementation qualification or live readiness.

For ONE distinct remaining62 Testnet Write scope (offset833632..892352), permit ONLY the explicit old873 bridge after independently reviewed exact source/native/signature/intent/rawchain/anchor/current14files and actual normal worker/parent/outer stop prove NO send callback, plus fresh finalized hash expiry/wholeBuffer/authority/rent/G0H2Clock/absentProgramData/source/funding. Preserve actual T parentwait1, absent typed T retirement receipt and consumed T0retirement grant/HOLD unchanged; no retrospective clean result/receipt/adoption/reentry/resend. Its5000UNKNOWN plus old15000 remain separately reserved.

Within that new scope, the exact approved D077/D078 normal before-send lifetime/sample-age rule may cover future eligible originals only: complete native/intent/current/raw/callback proof and trusted actual normal worker EXIT before a durable new retirement, fresh original expiry/fullstate before another original; healthy Writes in one worker. At most TWO guarded fresh read-only batches for the SAME original within120s/15HTTP; strict1s/40 remains. Possible send/partialresponse/platform/resource/source/account/authority/durability/incomplete native/uncertain exit stays terminalUNKNOWN/HOLD and never authorizes replacement. No per-Write/eligible-retirement new founder request within the reviewed package.

Maximum62 NEW sends/130 NEW native signatures, initial873bridge counts one of69remaining unsent allowances and at most68 further eligible retirements: cumulative70includingoldE76/933native/863send unchanged. New310000sendfee/650000reservation cap, fresh5000peroriginal/rent0, old20000UNKNOWN preserved; from G0995555000 this retains994885000floor. Original4315000sendfees/4665000reservations plus historicalP72/AU10000 stay bounded. No newrent/funding/keys/profile/identity/recipient/authority/economics. Fixed new expiry2026-10-30T08:37:14UTC/1793349434, global wall<=7200s across worker exits/restarts; no automatic renewal/new8h. Aggregateallscopesevidence+aux<=8GiB/free>=2GiB/ownedRSSswap<=2.5GiB and existing phase/status bounds remain.

FULL pinned Node contents at EVERY guard: NO D076/D079 timing exception. D075 applies only successfullyFINALIZED selected history, with full audits beforeEACHoriginal and afterdurableFINALIZED beforecursor/result; every retired/unsent/unfinalized/current/source/runtime/funding/rawjournal/anchor/authority input stays fresh at all sensitive boundaries forever. Preserve exactmessage/signature/durableatmostonce/original-onlyconfirmation/receipt/fullreadback/HOLD.

Prepare the smallest coherent dedicated implementation and proportionate changed checks, reuse unchanged evidence, independently review exact source/artifact/currentstate/counts/financial/resource/authority package, then bind distinct D074/D080 rights. Submitted originals require exact finality/receipts/fees; retired-unsent remainsUNKNOWN/reserved absent original-specific resolution. Full892352byteequalBuffer is endpoint before separately reviewed atomic deployment/Squads935, with NO upload exception. No standalone936+/Mainnet/main/economic/governance/M4waiver/founderacceptance or oldscope renewal. Preserve all originals/HOLDs and the interrupted clean-only U draft unchanged.

### D-081 — CONFIRMED / EXPIRED BEFORE ACTIVATION — Exact remaining62 successor window

The founder directly answers **“Autoriser cette fenêtre fixe”** to the exact question/card`51cb77bbfd9911579d5d3715538eb4c1f2b40b08db04b8ad1d93a69c02bd9b08`, authorizing only2026-10-30 14:00..16:00UTC (15:00..17:00Europe/Warsaw) for the unactivated D080 remaining62 scope with unchanged130native/62send/68futureeligible retirements,310000fees/650000reservations+old20000UNKNOWN and all original/security/identity/custody bounds. Trusted reply receipt: `/home/jerem/piv1-pilot-checkpoints/m5-authorized-retirement-final-upload-20261030-a/founder-D081-time-approval-expired.public.json`, SHA`78150817132d95709897565794cbd5ee7267080e6a69c2e5c75a57794e0f67a5`.

The first actual clock verification while processing that reply is2026-10-30 17:29:12UTC, already later than the authorized16:00UTC expiry. Actual human click time is UNKNOWN and is not backdated or inferred. No operational package/grant/rights/activation/once, private input, native signing, new submission or scope execution was created. Acceptance is recorded as **EXPIRED_BEFORE_ACTIVATION**, not valid live authority. It grants no automatic renewal, replacement window, resumed old scope or date shift. The reviewed source/qualification/proposals remain reusable at their unchanged scope; all old originals/HOLD/reserves and D080 history stay unchanged. Any different time rule still requires an explicit concrete founder decision before effects.

### D-082 — CONFIRMED — One immutable remaining62 execution window anchored to the new direct approval

The founder directly answers **“Autoriser cette fenêtre unique de deux heures”** to exactcard`8e0511eeaf043e2ad204a5e44399fefdaca956cb2b99b138b71cb7d7895484de` at `/home/jerem/piv1-pilot-checkpoints/m5-authorized-retirement-final-upload-20261030-a/remaining62-once-anchored-time.proposal.md`. This explicitly replaces ONLY the proposed time boundary for the still-unactivated remaining62 D080 scope; D081's expired14..16 approval and every consumed older scope remain unchanged. D074 supplies standing operational authority, D080 exact disposition/security/caps remain binding. No routine or per-Write reapproval inside this exact reviewed scope.

The unique new direct reply/card-bound approval is exclusively created with complete file/directoryfsync and exactreadback at `/home/jerem/piv1-pilot-checkpoints/m5-authorized-retirement-final-upload-20261030-a/founder-D082-once-anchored-time-approval.public.json`, SHA`2210f364cd0254500311b1bc155894d8aa111e310bb5d2d338eb1e97da97e358`. Trusted actual UTC freezes **T1793381846=2026-10-30 17:37:26UTC**, inside the approved acceptance interval1793381400..1793467800. Its expiry is EXACTLY **1793389046=2026-10-30 19:37:26UTC (20:37:26Europe/Warsaw)**, T+7200 and before hardstop1793475000. These exact values never move with binding/review delay, worker exits, retirement/restarts or later turns. Existing/partial/uncertain-record recreation, oldreplyreuse, backdating, rollingdeadline, daemon/delayedactivation and automaticrenewal are forbidden. Activation and each actual effect require valid unexpired exactrights; failed durability or expiry means HOLD. No grant/rights/live readiness is implied by policy acceptance alone.

Only existingBuffer833632..892352/62Writes873..934 under the exact accepted artifact/genesis/identities: max62new sends/130native-signatureattempts/68futureproven-normal-unsent retirements plusold873bridge,310000sendfees/650000conservativenativereservations plusall20000historicalUNKNOWN/floor994885000/no newrent/funding. Keep original933native/863send/70eligible remaining-upload limits. D080 completeoriginal/native/message/signature/intent/rawchain/anchor/actualnormalexit/noSend/expiry/fullstate proof is unchanged; preserveold873/Tactualwait1/no fabricatedoldtypedreceipt/no reentry/adoption/resend/possiblysubmittedreplacement. FULLNodeEVERYguard/noD076-D079timingexception; D075only successfulFINALIZED history fullbeforeEACHoriginal+afterdurableFINALIZED beforecursor; everycurrent/retired/unsent/unfinalized/source/runtime/authority/funding/rawjournal/anchor fresh, strict1s/40/120s/15HTTP/2same-originalfreshreads/exactsig/atmostonce/original-onlyreceipt-fullreadback/HOLD unchanged. No security/economic/governance/identity/custody change.

Reuse exactreviewed code/qualification and bind the computed immutableexpiry through the same five literal expiry/selfpath/hashchain projections, with no genericlauncher/framework/unchangedtest rerun. Refresh only new-scope decision/reply/source/time bindings and independently review the exactfinite package/rights before effects. Full892352byteBuffer plus submitted-original exactfinality/receipts/fees precede separately reviewed phase935 atomicdeployment/Squads underD074 with its own valid scope and no uploadexception. HistoricalUNKNOWN reserves remain unless resolved by their own exact evidence. No936+/Mainnet/main/economicinitialization/receiverprefunding/heartbeat/M4waiver or finalfounderacceptance is newly granted.


### D-083 — CONFIRMED — Advance authority for Testnet initialization and the first 10 SOL functional trial

On2026-10-30, after verified limited Testnet deployment at integration126de3c, the founder attaches “PIV1 — Testnet Initialization and First10SOL Functional Trial” and directly states **“autorisation approuvé par avance.”** The frozen directive is `/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/founder-directive.txt`, SHA`b19d3c6909664ea6ab6fb5580f75714021928d3884a944dfc6d78b8f35b3a551`; direct approval receipt SHA`4a33d25a9236d7ccee560c3e8e6c2a46b28d8351608d92646b901896d883b468`. This is NEW advance authority for the described bounded mission, not an extension of D074 or revival of any old grant. The direct advance approval supersedes the attachment's requirement for a later routine founder approval of the same exact permitted package; its concrete independent review, source/control/funding and admission gates remain mandatory before effects. No operational rights or unconditional live trigger follow from this policy record.

The authorized Testnet sequence is external permanent-recipient/operational funding at verified actual deficits; existing4-of-6 Squads/ALT initialization with exact frozen IN02 bytes and initiallyPaused=true; complete zero-economic-state/vault/governance verification; one applicable bounded guardian heartbeat; authenticated4-of-6 unpause; a first1000000000lamport contribution through PIV1, followed only after exact finalized success/accounting by9000000000additional lamports, for **at most10000000000lamports total contributions**. Use the existing one-time initial recognized-pending→principal bootstrap AFTER both successful contributions, then the protected historical-principal SOL→JitoSOL path only when its actual state, epoch, fees, rounding, HWM and custody predicates permit. Do not bootstrap after1SOL and silently force the remaining9SOL into initial principal. This uses existing program behavior, not a changed economic rule or direct pending-stake shortcut.

Preserve the deployed accepted892352-byte ELF, exact existing Program/ProgramData/Squads/guardians/threshold/ALT/PIV PDAs, frozen recipients and all economics/security requirements. D061 address-only recipients and D062 reserved receiver addresses control over the obsolete P4 vault1/2/System-empty profile; no receiver application deployment, private Program-ID key reopening or receiver CPI is authorized. Verify the designated Source`4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna` and approved operational payer roles through current exact control/sufficiency evidence. Past Source control and the six-role deployment profile are separate facts. Reuse an existing approved signing route only under a NEW exact reviewed route/message/destination/amount/grant; do not assume it signs arbitrary PIV instructions or discover unrelated credentials. An explicitly reviewed Source→existing operational payer funding leg may support the contribution signer. Setup rent and fees require separately enumerated finite caps and external funding; they are not principal, beneficiary distributions, KIF or a deduction from full contribution value.

Before effects, complete ONE concise consolidated plan/card and independent exact package review: current Testnet genesis/deployment/protocol/owner/authority/Squads indices/ALT/warmup/Clock/16target states; derived addresses/sizes/runtime rent deficits; existing signer roles/control; each exact message/amount/cap/ordering/postcondition; fees/rents/funding/resources; fresh original validity/40heights/1second gates; durable original/at-most-once intent; finalized confirmation/readback and UNKNOWN/HOLD/original-signature-only recovery. Freeze the initializer Clock anchor BEFORE storage/votes and never mutate approved stored bytes. Bind distinct finite new-scope rights/time; old D082/W/935 expiry, consumed once records, originals and all30000historicalUNKNOWN/HOLD remain unchanged. No old timing exception is extended to post935. Reuse unchanged passing evidence and the proven dedicated execution approach; no generic launcher rebuild or unchanged test rerun.

Success requires actual initialized state, correctly received contributions and staked units as permitted, plus a compact custody/principal/HWM/pending/activity/pool-rate baseline. Propose a read-only48–72hour observation, without claiming any schedule/background work. Keep at least10days BETWEEN successful distribution preparations and actual initial-cycle/positive-yield/withdrawal-minimum predicates; no promised payout date, clock acceleration, forced staking or alternate DEX. Future distribution tests remain preparation until genuine conditions and their exact separate authority allow execution. An increase to20SOL requires separate explicit approval; it is not included here. No Mainnet/real-value movement, redeploy/upgrade, new economy/recipient/governance/key selection, main publication, old uncertainty clearance, M4 waiver or final founder acceptance. Missing sensitive decisions or an unresolved actual transaction still require STOP; ordinary covered preparation and reviewed execution need no repetitive founder approvals.

### D-084 — CONFIRMED — One explicit original945 security disposition and dedicated paused-initialization completion

On2026-10-30 the founder directly answers **“Autoriser cette exception unique”** to the independently reviewed exact proposal `original945-security-disposition-and-two-operation-completion.proposal.md`, SHA`f162701e541cf1986878df2e1505b5dcad14d12241b53f8f2de48b7e7bf3c0fa`, proposal review`8e6fd73d336e82d4f33c57a6ee7325743fb0ecf29dba6b11bc679b77cc3fac36`. Durable direct approval: `/home/jerem/piv1-pilot-checkpoints/m5-initialization-functional-trial-20261030-a/founder-original945-security-approval.public.json`, SHA`e595a22071bcbd38b7734a932134958951eba8806363445bad41bf68629eb5e9`, recorded21:14:04UTC. The complete exact card controls. This is a new narrow security exception to D083 original-signature-only recovery, not routine mission reapproval or code validation.

Permit exactly ONE disposition of expired original945 `NbUbDY2k5k5eoc5JNGsABRiyYcqtZ6soe1P9vRWvDooK9XfUwHDh755bv91gzSNHdLguy9Q6Eh9antc47QdHVTK` / wireSHA`863fdb9dce81f40e11c92a02d879ec6289cf6cbcf55ecabd452e8fa33b2c1885`, despite its explicitly UNKNOWN worker normal exit/noninclusion/finality/fees, for ONE new original executing the same stored Squads transaction1 and ONE following paused heartbeat946. Preserve its original/HOLD/raw/counters and10000uncertain fee reservation; do not claim old D080 normal-worker-exit eligibility. Fresh old-hash expiry and exact pending PRE945/four approvals/16absent targets are mandatory before a new original. Conflicting evidence stops admission. Never resend or modify the old original; no further automatic retirement/replacement/reentry/retry is permitted.

New scope caps:2native transaction-signing calls/3Ed25519 slots/2sends,15000expected/20000maximum new fee reservations; preserve old90000reserved separately and bound old+new at110000. Preserve40000UNKNOWN (historical30000+94510000) and370000conservative reserve. H2 initialization rent exactly25384760, retaining650240; G0 pays external fees. Keep exact accepted ELF/Program/ProgramData/Vault0/guardians4-of-6/ALT/stored313B initializer/1445B compact/frozenClock458631982/1793392774/recipients/economics. No new storage, votes, receiver funding, Source access, unpause, contribution or economic change occurs under this exception.

Before effects, implement and independently review the small distinct dedicated two-operation owner/journal using existing pinned tooling/signing/transport/pure predicates, proportionate changed-behavior and one actual-full-guard/mock-effect qualification, exact finite package and fresh rights. New maximum1800s window freezes once at technical activation after this policy and readiness; oldA expiry/grant/once remain consumed and unchanged. Keep1GiB ownedRSS+swap/free2GiB plus evidence headroom, full fresh Node/source/build/selected historical/unfinalized/current sidecar/journal/anchor proofs at every guard, fees/rent/authority/Clock,1second/40height, durable original/at-most-once intent/one send/maxRetries0/raw capture, actual Ed25519 and exact original receipts/compiledCPI/full60readback. New worker actual wait/exit and owned cleanup must be durable. No upload audit timing exception extends. Any new uncertainty/failure consumes the scope into HOLD with zero additional replacement authority. D083 later mission preparation remains standing, but this exception stops after paused initialization+heartbeat; no Mainnet/main/M4 waiver/final founder acceptance. Policy approval is not technical validation or a live trigger.

### D-085 — CONFIRMED — Bounded current-scope finalized-sidecar audit timing for the D083 functional trial

On2026-10-30 the founder directly answers **“Autoriser cette exception bornée”** to the exact reviewed card `/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-trial-finalized-history-audit-timing.proposal.md`, SHA`65770506a1059e007befcd949cffcd1ca1818adf4174c1ce84aa31aa5c492aef`; independent card review SHA`947d4ca2f158598ad52df63df3c280062107418b7faf551bba20c3f7a4eec785`. Durable direct receipt `/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/founder-functional-closed-history-timing-approval.public.json`, SHA`050f73e6585517a2a514ec6df5988414fa42ee8c0947396793e564173b60eab4`, recorded23:09:21UTC. The complete exact card controls. This is NEW policy authority for ONLY the new eleven-operation D083 scope; it does not inherit or broaden D075, renew D084 or any consumed grant, validate code, or trigger live operations.

Only sidecar bytes of earlier operations already FINALIZED within that NEW scope may use deferred intermediate auditing. Fully read/hash/replay every selected closed sidecar before EACH original and again BEFORE exposing ANY new FINALIZED record/cursor or terminal RESULT; full replay on entry/reopen, with no renewed rights or reentry. Within that ONE original, only an implementation-owned private immutable in-process proof of its exact validated closed inventory/digests/scope/original/semantics may avoid repeated closed-sidecar byte reads. No caller-supplied, persisted, global or cross-original proof; invalidate at phase transition/HOLD/audit failure. No repair, adoption, resign/resend, automatic retirement/replacement or uncertainty clearance.

The founder explicitly accepts that corruption of an earlier current-scope finalized sidecar after its full audit can be detected AFTER the current native signing call or send. The mandatory closing full audit must HOLD before exposing FINALIZED/cursor/RESULT or starting a dependent original. Keep full fresh Node/source/build/ELF/ALL fixed historical D084+old945 bytes, current raw journal and independent anchor, complete current inventory/record chain/loaded facts and EVERY current/unfinalized sidecar at EVERY guard. Current cluster/genesis/account/Clock/authority/fee/rent/funding/blockhash/1second/40height gates, durable original/at-most-once intent/maxRetries0, exact signatures/compiled CPI/full63 receipts and original-signature-only recovery remain unchanged. No current/unfinalized timing exception follows.

Exact sequence remains Source10b external lamports to H2; seven existing transaction2/proposal2/Squads4-of-6 unpause packets;1b contribution then9b only after exact finalized first success; ONE initial recognized-pending-to-principal bootstrap only AFTER BOTH. Maximum11 native transaction-signing calls/11 sends/16 Ed25519 slots;110000 total fee reservations splitSource10000/G0100000; external Squads rent7884160; full10b contribution value; G0floor994885000+370000reserve/H2floor650240; all40000historicalUNKNOWN and old945 uncertainty/HOLD preserved; ZERO extra retirements/replacements/reentries. Keep the same Program/ELF/ProgramData/Vault0/guardians/ALT/frozen configuration/recipients/economics and exact63-account union including the absent authority PDA without creation. No staking, extra10SOL, DEX, upgrade, Mainnet/main publication, M4 waiver or founder acceptance.

Before effects, independently review the smallest scoped implementation using existing dedicated primitives and perform ONE proportionate changed qualification, preserving all previous failures. Only after it passes bind exact new package/rights/Source grant/control/once and a once-fixed maximum1800second technical-activation window with1GiB ownedRSS+swap/2GiB free plus headroom/8GiB aggregate evidence. This policy supplies no active time or unconditional live authority. If that bounded trial still fails, preserve it and stop; no renewed incremental optimization loop. Unchanged build/production/runtime evidence is reused; no generic launcher rebuild or new validation framework is authorized by this exception.

### D-086 — CONFIRMED — One fresh namespace-B startup after zero-original namespace-A HOLD

On2026-10-31 Europe/Warsaw the founder directly answers **“Autoriser ce démarrage unique”** to exact reviewed cardv2 `/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/functional-startup-zero-original-disposition.proposal-v2.md`, SHA`a5c116354f1b26fb0fe97fd33b642a26d6209d80df52aa4cd08e4f944bb5a866`; independent review`69175efc86be1ab88e19533bec4b498c6434251877e4db36fa3869182de0edf1`. Direct durable receipt `/home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-a/founder-functional-startup-b-approval.public.json`, SHA`e28c14b165d2a8a6b9dfcdf6c68abc7ff4381a78fee84ed6b2e8ee6509d44b1d`, recorded2026-10-30T23:53:39UTC. The complete exact card controls. This grants ONE distinct namespaceB/scope`PIV1_D083_FUNCTIONAL_TRIAL11_TESTNET_20261030_B` and separate Source sub-scope using the unchanged qualified D085 algorithms and explicit same timing-policy rebind. It does not renew A or its time, clear a HOLD or uncertainty, replace a transaction, or allow another automatic startup after B.

A's root command wrongly added-I/-S; strict matcher requires exactly python,-B,SELF. Generic ValueError does not identify a unique throwing predicate. Actual worker was killed-9/non-normal, not recast as normal. Source-bound absent engine/anchor/Source input/auth/attempt and no-delete ordering support zero new engine RPC/original/native/send/fee reservation; all A once/HOLD/grants/window/raw proofs remain immutable and consumed. No new fee uncertainty is invented. Preserve old945 unknown normal-exit/noninclusion/finality/fees, historical40000UNKNOWN/370000reserve and consumed D084.

Before effects project only namespace/scope/authority receipt/sourceCommit/hash literals, independently review exact B public package and command, reuse D085 full11 qualification report`ef1ea8562b8a0f5480f34fa7bc3955b49e15d7700063a325cfe8a434099a9120`/review`e29057fbf8e9953ac54c742f78b1fd7c65a5476f60e0e1b2faf75867f4ea688e`; no unchanged host rerun, matcher weakening, launcher framework or algorithm change. Exact parent cmdline must be `/usr/bin/python3 -B /home/jerem/piv1-pilot-checkpoints/m5-functional-funding-unpause-contribution-20261030-b/execute-functional-trial11.active.py`; optional wrappers must exec that three-entry argv. Fix ONE new maximum1800second B window durably only at technical activation after this acceptance/static readiness/independent exact package review, no extension on restart. Bind distinct B package/authority/active/native grant/Source root grant/readiness/rights and owner-only once explicitly to D086 and D085. Source inputs/attempt only from worker; Source control UNKNOWN until exact new signature verified before send.

Same11 native calls/11 sends/16Ed slots, exact Source10b→H2, seven Squads unpause packets,1b verified before9b, ONE initial bootstrap AFTER BOTH;110000fee reservations(Source10000/G0100000), external rent7884160, G0floor994885000+370000reserve/H2floor650240, no changed identities/ELF/configuration/recipients/economics. Exact D085 private per-original closed-sidecar proof/delayed-corruption risk/full-before-original-and-before-FINALIZED/cursor/RESULT plus full fresh Node/fixed history/current sidecars/raw journal/anchor/loadedfacts/dynamic1second40height/durable-original/at-most-once/Ed/CPI/full63 remain. Keep1GiB ownedRSS+swap/2GiB free plus headroom/8GiB evidence. ZERO further startup attempts, transaction replacements/retirements/resigning/resending/reentry. No staking/extra10SOL/DEX/upgrade/Mainnet/main/M4 waiver/founder acceptance. Policy approval supplies no active time or unconditional live trigger.

### D-087 — CONFIRMED — Standing founder authority through the complete PIV1 Testnet functional lifecycle

On2026-10-31 Europe/Warsaw the founder directly authorizes **all necessary PIV1 development, testing and operational actions on Solana Testnet until the functional test lifecycle is completed**. Exact direct directive `/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-standing-testnet-directive.md`, SHA`d758e53582a6da4492c5d5fa42f74c8e53e94dd0b69e47ef97dda5ddd2585db5`; durable direct receipt `/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-standing-testnet-approval.public.json`, SHA`6c14b3976dc4c2e1df58332498929ebd375b704a5d15f6d6c1d66f5280ec18fd`, recorded2026-10-31T10:15:25UTC (11:15:25 Europe/Warsaw). The full exact human directive controls. This is standing Testnet operational and development authority, not merely deployment preparation, a single transaction/window approval or final founder acceptance.

The mandate includes code corrections, independently reviewed upgrades of the existing PIV1 program through existing Squads six-guardian4-of-6 governance, initialization, bounded Testnet SOL movements, JitoSOL staking, yield accounting, delayed withdrawals, native beneficiary settlement/distributions, compounding, KIF and governance testing. Continue successive bounded reviewed technical scopes autonomously; do NOT request routine founder reapproval for each transaction/signature/upgrade/correction/window. Set reasonable finite technical budgets/windows from verified wallet balances, actual rent/fees/resource headroom and exact reviewed scope. Record fresh distinct packages/rights/originals/receipts; old consumed grants/once/windows and failed/HOLD evidence remain consumed and immutable. No stale signatures, implicit renewal, uncertainty clearance or blind replacement/rebroadcast follows.

Immediate priority: diagnose the principal-staking rounding blocker, implement the smallest safe Testnet correction, upgrade the existing governed program if required and run the real lifecycle with the existing10SOL. Experimental economic-policy adjustments may be selected/tested under this mandate ONLY as clearly marked **PROVISIONAL / TESTNET ONLY**; they do not become accepted Mainnet rules. Preserve principal accounting, recorded HWM, actual asset valuation and no fictitious yield. Test competing solutions where technically necessary. Preserve source reviews, targeted tests, actual multisig signatures, separate financial categories/exact original receipts/UNKNOWN-HOLD safeguards and actual security/freshness/account/CPI checks. No unrelated private-key access/disclosure, wallet drain, authority renunciation or Mainnet operation.

Ask the founder only for a genuinely unresolved decision that cannot safely remain a Testnet-only experiment, or for an action outside this mandate. Mainnet deployment/funds, final economic-policy acceptance and irreversible Mainnet authority changes ALWAYS require separate explicit founder approval. This supersedes older no-upgrade/no-additional-Testnet-write/per-scope-founder-window restrictions only for new D087-reviewed Testnet scopes; it does not rerun a consumed scope, adopt an uncertain transaction, waive M4, authorize main publication or declare public readiness. Keep accepted economics/specification as the baseline; disclose exact PROVISIONAL deviations separately. Completion requires a verified functional Testnet lifecycle, not simply a deployed binary.

**PROVISIONAL / TESTNET ONLY — bounded Write audit-timing correction.** The subsequent direct founder request “Implement one bounded Write audit-timing correction,” resuming `724587d`, authorizes implementation, focused independent security review, proportionate changed-path tests and ONE bounded real read-only admission qualification. This is a new explicitly reviewed D087 timing policy, not an extension inherited from D075/D085. Move fresh-state-independent full source/history/held-evidence audits and bounded evidence-volume budgeting before the fresh RPC; bind their verified identities/inventory to a private immutable operation-local proof, with no persisted/caller/global proof or reuse across originals/restarts. Preserve complete originals, all UNKNOWN/HOLD records and financial reservations. Before effects retain complete historical identity/inventory checks and full current authority/control/message/WAL/anchor/evidence checks, full Buffer/account/custody/rent/context/Clock/fee/blockhash/signature/original-lifetime gates and the strict request-start1second/40-height limits. Preserve full audits at required original/finalized/terminal boundaries. Any mismatch invalidates the proof and causes HOLD; no proof repair, unknown promotion, uncertainty clearance, automatic replacement or deliberate audit deferral beyond an effect. Review must disclose the residual sequential last-file-observation-to-effect race and any intervening durability/callback boundary rather than claiming atomic filesystem integrity.

The qualification has a distinct finite public read-only scope with ZERO signature/native/send/fee rights, no old Store reopen or I235/J reuse. Require complete request-start-through-current-checks/proof-validation timing; practical observed margin is at least100ms (qualification at most0.900seconds), without changing the production1.000second bound. A single pass proves one observation, not sustained throughput or live authority; only then prepare a distinct independently reviewed remaining continuation from verified full Buffer bytes. On qualification failure stop further live attempts and report one justified alternative. No new framework, unchanged-suite campaign, Mainnet action, economic change or consumed-scope renewal follows. Exact implementation/qualification receipts and current status belong in the pilot checkpoint, not this standing decision text.

### D-088 — CONFIRMED — PROVISIONAL Testnet-only two-second freshness for the remaining604LoaderWrites

The founder explicitly approves the exact [security exception cardv2](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/write-admission-two-second-boundary.proposal-v2.md), SHA `9b1024ffa357842f05aab57ca696fea902bcd4cd76e92c264ddc2f102bfe8aaa`. [Direct approval receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-two-second-write-approval.public.json) and its exact directive are preserved. This supersedes only the request-start freshness boundary for the remaining604ELFLoaderWrites, phases235..838/offset221792..798544, into existing Buffer `HJSB6xLyKxMet5sxXrc5SMpppXxF9BcLAvSaCxPVfroE`, G0authority `BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT`, artifact SHA `beb0bd71e0b675355b2f6f584436a587f6e332c02da5fbc39d04a0092fcc1819`, and authenticated Testnet genesis. Maximum request start through immediate native/send admission becomes2.000seconds; the independent age-since-receive1.000second gate remains, and ALL other operations retain1.000second. This is **PROVISIONAL / TESTNET ONLY**, with up to1additional second of permitted client-observed response age, not compensation by40heights or proof of provider bank affinity. No inherited D075/D085 exception or Mainnet/economic acceptance.

Implement only the explicit policy binding/time change, reuse unchanged evidence, obtain focused independent review and proportional changed-path tests, then ONE distinct fresh read-only qualification requiring at least100ms observed margin (at most1.900seconds). Preserve full account/Buffer/authority/rent/context/Clock/fee/signature/original blockhash and40-height gates, historical/current/source/WAL/anchor integrity, required full audits, private proof timing and immediate pre-effect checks. All old originals, UNKNOWN/HOLDs, consumed once/windows,80000uncertainty/held reservations and separate370000reserve remain immutable; no resign/resend/replacement/adoption/automatic retirement follows. If the qualification passes, continue the remaining upload through exact independently reviewed finite scopes under standing D087 without routine founder reapproval. If it fails, stop and report the specific blocker; no further speculative optimization. Each new scope still needs exact source/artifact/evidence/identities/balances, budgets/rights/window and original-only recovery review; this policy approval alone creates no active scope or renewed old right. No Mainnet or economic changes.


### D-089 — CONFIRMED — PROVISIONAL Testnet-only simplified remaining537 Loader upload

The founder directly approves the exact [simplified Loader directive](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-simplified-loader-D089-directive.md), SHA `118bf675bfc2aa823ef7a3488d0cbbb1a0541e0495299dece921d0d8e07f692b`; [durable approval receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-simplified-loader-D089-approval.public.json), SHA `e5991eefea7132a6d33e318edb15159d1bccc1c334031b2cfe74c03f00a71027`, recorded2026-11-01T20:35:50UTC (21:35:50 Europe/Warsaw), after checkpoint `1dfa90c`. This is a new explicit security decision, **PROVISIONAL / TESTNET ONLY**, superseding only the relevant D088 request-start boundary and D087/D088 immutable source/artifact/history/held-body audit timing for the remaining537 canonical ELF LoaderWrites, logical302..838, offset285844..798544, into existing Buffer `HJSB6xLyKxMet5sxXrc5SMpppXxF9BcLAvSaCxPVfroE`, currentG0 `BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT`, approved798544-byte artifact SHA `beb0bd71e0b675355b2f6f584436a587f6e332c02da5fbc39d04a0092fcc1819`, authenticated Testnet genesis `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`.

Maximum request-start through final native/send admission becomes10.000seconds ONLY for those LoaderWrites. Keep independent1.000second response-receive age, valid original blockhash/minimum40heights, exact signed messages, authority, fee/current-state integrity, confirmation, transaction-specific authority/budgets, durable original/intent journal, signature/receipt and UNKNOWN/HOLD checks unchanged. Fully audit immutable source/artifact/history/held evidence at opening and closing of each independently reviewed finite batch of at most100Writes, rather than rereading complete historical bodies between individual Writes. The founder expressly accepts that historical corruption may be detected at a batch boundary after some Writes. Bind a fresh private immutable batch proof to its exact scope/range/inputs; no persisted/caller/global/restart proof reuse or current/unfinalized audit deferral. Actual current authority/control/signer/WAL/anchor/original/durability checks remain before effects; any detected mismatch latches HOLD and blocks another effect/CLEAN. Full terminal audit precedes CLEAN exposure; failure may follow irreversible Writes and never repairs or adopts evidence. Preserve signed N302 and all older consumed originals/rights/HOLDs,95000held/uncertain and370000separate reserve, protected10SOLprincipal/HWM; no blind replay/resign/resend/adoption or uncertainty clearance.

Implement the smallest change in the existing dedicated client; reuse passing evidence, signing infrastructure, ELF and Buffer. Require focused changed-path tests, independent security review and ONE distinct bounded read-only admission qualification, with practical margin under BOTH new limits (at least100ms: request<=9.900seconds and receive<=0.900seconds). No old qualification/once/window is reopened. If transport remains too slow/inconsistent, identify the actual narrow transport/provider blocker and assess ONE existing compatible alternative with exact Testnet genesis/commitment/endpoint behavior; no open-ended campaign. Each later live batch requires fresh independently reviewed exact source/artifact/state/authority/balance/fee/resource/finite-window package and fresh original transactions; continue autonomously after independently verified CLEAN batches under D087. This decision grants no unreviewed active package or renewal of a consumed scope.

After complete798544-byte Buffer verification against the approved artifact and expected full state, perform the existing Squads4-of-6 governed upgrade of the SAME Program ID under the existing exact reviewed authority. Verify ProgramData capacity, initialized accounts, recipients/governance, upgrade finality/effective slot, then fresh pool-state simulation/custody checks and real existing10SOL staking under the qualified PROVISIONAL initial-rounding experiment. Continue genuine functional lifecycle only when real protocol/timing conditions hold; retain principal/HWM/actual valuation/no fictitious yield. D089's upload exception DOES NOT apply to Squads, program upgrade execution, staking, custody or distributions; those existing security policies remain unchanged. No replacement Buffer/Program ID, reinitialization, authority renunciation, Mainnet, final economic acceptance, main publication, M4 waiver or public readiness follows. Stop safely on material security/transaction ambiguity, preserve exact evidence and report the narrow blocker. Implementation/results belong in the pilot checkpoint.


### D-090 — CONFIRMED — PROVISIONAL Testnet-only three-second receive age for remaining507 LoaderWrites

The founder directly approves the [exact D090 directive](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-loader-receive-age-D090-directive.md), SHA `b586f349abe47aa1da246498e840004fda9137c1c2350ffba381deff214ce3d8`; [durable direct receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-loader-receive-age-D090-approval.public.json), SHA `d847b2e6204144ba6c266912adbd78c6a569aee5b49f0818cb6d30b2c5bb1d95`, recorded2026-11-01T21:46:06UTC (22:46:06 Europe/Warsaw), after checkpoint `c7efa6d`. **PROVISIONAL / TESTNET ONLY:** supersede ONLY D089's independent post-RPC-response receive-age boundary from1.000 to3.000seconds for remaining507canonical ELF LoaderWrites, logical332..838/offset314524..798544, into existing Buffer `HJSB6xLyKxMet5sxXrc5SMpppXxF9BcLAvSaCxPVfroE`, unchanged G0 `BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT`, artifact SHA `beb0bd71e0b675355b2f6f584436a587f6e332c02da5fbc39d04a0092fcc1819`, authenticated Testnet genesis. The founder explicitly accepts up to2additional seconds of permitted response age for this narrow scope. Keep request-start10.000seconds/valid original blockhash/minimum40heights, account authority/current-state integrity, exact messages/signatures/fees/financial reservations, durability, confirmation and UNKNOWN/HOLD protections. D089 batch opening/closing full immutable audits and accepted historical-corruption-after-effect interval remain unchanged. Other phases/operations, Squads upgrades, custody, staking and distributions retain their existing security requirements.

Implement the smallest existing-client policy correction, focused independent review, proportional changed-path tests and ONE distinct bounded caps0 read-only qualification with practical timing margin (implementation target at least100ms under both limits: request<=9.900seconds/receive<=2.900seconds). Reuse source-bound passing evidence; no launcher/framework rebuild, unchanged-suite rerun or optimization campaign. Policy approval creates no active package/rights/window and renews no consumed scope. Preserve O332 and EVERY earlier original/consumed right/HOLD,100000UNKNOWN/held reservations (40000historical+60000mission) and separate370000reserve; receipt/finality/fee uncertainty stays UNKNOWN without exact original proof. Never replay, resign, resend, adopt or rebind an old uncertain transaction.

After qualification PASS, prepare a distinct independently reviewed continuation from verified314524. Before any continuation complete required full historical reopening audits, verify O332 expiry/technical eligibility, exact current full Buffer/authority/balances/no competing writer, finite technical budgets/windows and fresh originals. Execute reviewed batches of at most100Writes under standing D087; continue autonomously only after independently verified CLEAN checkpoints. Material security failure/transaction ambiguity requires safe STOP and preserved exact evidence. After full798544-byte Buffer verification perform the existing same-Program Squads4-of-6 upgrade, then actual existing10SOL JitoSOL staking validation under the qualified PROVISIONAL initial-rounding experiment and unchanged custody/HWM/actual-value/no-fictitious-yield controls. No Mainnet/economic acceptance, replacement Buffer/Program, reinitialization, authority renunciation, main publication, M4 waiver or public readiness. Implementation/results belong in the pilot checkpoint.


### D-091 — CONFIRMED — PROVISIONAL Testnet-only twenty-second request age for remaining355 Loader Writes

On2026-11-02 Europe/Warsaw the founder explicitly approves the exact [twenty-second Loader directive](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-loader-request-age-D091-directive.md), SHA `00804d39b8afcae01a1ee6e750d3181085b24b2fc599cb8f5499960e929694f9`; [durable approval receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-loader-request-age-D091-approval.public.json), SHA `ff81323b617448cb671658f5ba00478b181c7547cac91dcd66f06411ff85b7f8`, from checkpoint `d0910c0`. This is a confirmed security decision, not a proposal awaiting approval. It supersedes ONLY D089/D090's10.000-second request-start boundary for the remaining355 canonical ELF Loader Writes, logical484..838/offset459836..798544, into existing Buffer `HJSB6xLyKxMet5sxXrc5SMpppXxF9BcLAvSaCxPVfroE`, exact G0 authority, approved798544-byte artifact SHA `beb0bd71e0b675355b2f6f584436a587f6e332c02da5fbc39d04a0092fcc1819` and authenticated Solana Testnet genesis. Request start through final native/send admission may be at most20.000 seconds; independent post-response age stays3.000 seconds, observed remaining-block-height margin40, reviewed batch at most100 Writes. Existing100ms qualification margins are19.900/2.900 seconds where applicable. Further increases are not authorized.

The added10-second exposure permits older account/authority/Buffer/fee/validity observations and more real blockhash lifetime consumption before an effect. Finalized/minContextSlot and receive-age bounds do not establish wall-clock snapshot age, physical bank affinity, absence of external writers or an atomic observation-to-effect guarantee. Preserve fresh authenticated full-context/current-account/authority/Buffer checks, exact original/message/signature and blockhash validity/lifetime, funding/financial reservations, source/history/current WAL/anchor/durability, at-most-once sends, finality/readback and UNKNOWN/HOLD. No transport/endpoint/account-collection/signing/submission change follows. Governance, Squads upgrade, staking, CPI and economics keep their separate existing security rules; this exception is PROVISIONAL / TESTNET ONLY and grants no Mainnet or economic-policy change.

Obtain focused independent review and only changed-path tests for20-second acceptance/refusal with unchanged3-second/40-height boundaries; reuse unchanged B/Q/R/S/T evidence and qualifications. Observe only exact original T484 signature/status/receipt/expiry/current state, preserve its uncertainty and5000 reservation, and obtain independent technical disposition before any distinct fresh continuation. Preserve all120000 held and separate370000 reserve, every old original/HOLD/consumed scope. Under standing D087 a reviewed prospective one-slot native/Ed cap correction may be derived from actual consumption without raising the6m financial cap; no old scope/right is renewed. New finite reviewed packages/rights/current gates are mandatory. On CLEAN continue automatically toward full Buffer/same Program Squads4-of-6 upgrade and protected10 SOL staking; on genuine new ambiguity or failed safety condition STOP and retain exact evidence, never replay/resign/resend/replace/adopt an uncertain original. Policy approval alone activates no execution right.


### D-092 — CONFIRMED — PROVISIONAL Testnet-only historical audit timing for eight governed operations

After checkpoint `1e4c226`, the founder directly approved the exact [eight-operation proposal v2](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/governed-eight-operation-historical-audit-timing.proposal-v2.md), SHA `e8fbe5bd2956730ee3c2b57334dbecf7bd51f615cf40c0d79cc4df8db5211914`; [durable direct approval](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-governed-eight-operation-D092-approval.public.json), SHA `f3698cebd0548ae2d2a3bad01da5d86237aef39b178884cebd2953cad35c788e`. **PROVISIONAL / TESTNET ONLY**, operations839..846 ONLY: existing Buffer handover, Squads transaction/proposal creation, four genuine guardian approvals and SAME existing Program upgrade. Existing identities, Squads4-of-6,798544-byte ELF SHA `beb0bd71e0b675355b2f6f584436a587f6e332c02da5fbc39d04a0092fcc1819` and standing D087 remain unchanged. No Loader, staking, distribution, other lifecycle or Mainnet operation inherits this exception.

Full exact source/artifact/history/held byte, identity and inventory audits remain required before EACH new original, before EACH fresh before_sign/before_send admission RPC, before FINALIZED/cursor/RESULT exposure and at terminal/reopening boundaries. Between these boundaries, permit only a private immutable historical proof bound to ONE original and ONE admission, exact package/message/lifetime/phase/paths/digests, with fresh complete historical identities/inventories at every existing callback/final cutoff. No persisted/global/caller/restart/cross-original proof reuse, reseal after failure or cached execution authority. Eligible historical-held files are exact reviewed immutable PUBLIC evidence from consumed PRIOR scopes even where finality is UNKNOWN. Current scope/original/newly changed or unfinalized evidence, sidecars/raw WAL/anchor/native/signature/control files remain ineligible, including current-original evidence after FINALIZED until required full close. Active source/Node/control membership overrides historical selection. All currently required source/Node/dependency/artifact checks, current controls/original/messages/signatures/WAL/anchor/durability and fresh authenticated accounts/Clock/rent/fee/balances/authority/blockhash/lifetime checks remain. Keep original nonLoader1.000-second post-response freshness and at least40 observed remaining block heights.

The founder explicitly accepts that corruption of old historical/held bodies undetected by fresh identities/inventories may be discovered by the next full audit AFTER the current signature/send; a later HOLD cannot undo that effect. Any detected mismatch/uncertainty still latches HOLD and forbids another effect. Preserve every old original/HOLD/consumed scope/reservation,125000held/uncertain and370000separate reserve, protected10SOLprincipal/HWM/actual valuation/no fictitious yield. Existing855native/858Ed/847send mission ceilings leave8operations/11slots/8sends;55000fees/6502400rent remain conditional on fresh quotes/balances, no new funding/spending grant.

Policy approval is not implementation or live GO. Require the smallest existing-admission change, focused independent security review/changed-path tests and ONE distinct bounded zero-effect read-only qualification with at least100ms margin under1second. Review explicit finite CPU/wall/memory/disk/RPC bounds from the retained diagnostic; no repeated diagnostic, CPU-only workaround, automatic refresh/retry, old scope renewal, timing relaxation or transaction before all gates pass. On qualification failure STOP with evidence. Staking retains its original security requirements and separate exact reviewed D087 scope. No Mainnet, economic-policy acceptance, authority renunciation or public readiness follows.


### D-093 — CONFIRMED — PROVISIONAL Testnet-only admission boundary for eight governed upgrade operations

After checkpoint `f0f8cccb98f8dbd945d0e06214a56601f2e321a3`, the founder explicitly approves the exact [governed admission proposal](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/governed-eight-operation-admission-boundary.proposal.md), SHA `a5208fdff276c367fc1865b3e6c606c7a26813bf0cf6b29a07f55b9c6e0fa4ea`; [direct directive](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-governed-admission-D093-directive.md), SHA `642b2035a2d9514f50a4ec776c4a974042457c97474e1fb53ab704844ff33637`; [durable approval receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-governed-admission-D093-approval.public.json), SHA `7a7d07297627fe858397fc504c9406f61d9a054e2cb6b5c674e981ed8087b1d7`. No more recent explicit canonical decision conflicts. **PROVISIONAL / TESTNET ONLY, operations839..846 ONLY:** same Buffer handover, Squads transaction/proposal creation, four genuine guardian approvals and SAME Program upgrade. Existing six guardians/4-of-6 Squads, identities, approved798544-byte ELF and D087 mandate remain unchanged.

Supersede only D092's additional FULL old-body audit after BIND before EACH admission and its1.000-second receive-age boundary for this exact scope. ONE complete immutable PUBLIC historical/old-held body audit BEFORE obtaining EACH original's fresh blockhash may cover BOTH before_sign/before_send admissions of that SAME original. Bind the private immutable proof once to exact package/phase/template/new message/lifetime/inputs. Fresh complete historical inputs/identities/inventories remain required after BIND, before EACH admission RPC, at every callback and final cutoff. Keep complete required historical audit before FINALIZED/cursor/RESULT closure and at terminal/reopening boundaries. All CURRENT source/Node/dependency/artifact/controls/WAL/anchor/original/signature/account/authority/Clock/rent/fee/funding/integrity/durability/execution checks remain at their required boundaries. Active current membership overrides historical selection. No proof reuse across originals/restarts, resealing after failure, old-reference rebind or cached execution authority.

Only these eight governed operations' admission post-response age may be<=3.000seconds; ONE new distinct bounded caps0 real qualification must complete the ACTUAL final admission<=2.900seconds, with independent original validity, coherent current accounts, exact fee/authority/financial controls and>=40 observed remaining block heights. No intermediate refusal/synthetic timing is PASS. Other operations, staking/economics/other programs/Mainnet retain existing requirements. The founder accepts delayed detection of some old-body corruption until after signing/sending and potentially older current-state observations; no additional timing increase or audit removal is authorized.

Preserve every prior original/HOLD/consumed scope,125000held/uncertain,370000separate reserve, protected10SOLprincipal/HWM and existing financial/native/signature/send caps; no funding/economic/newProgram/reinitialization/irreversible authority removal. Policy approval is not implementation or live GO. Require minimal existing-client change, focused changed testing and independent security review, then the single real qualification. If FAIL, STOP safely without retry/relaxation. If PASS and exact live gates independently reviewed, proceed under D087 through existing Squads upgrade/finalized exact ProgramData/protected state verification, then separately reviewed10SOL JitoSOL staking with unchanged security. Reuse unchanged evidence; no framework, unchanged-suite rerun or preparation campaign. Publish on integration/piv1-testnet only; no Mainnet/public-readiness or final economic acceptance.

### D-094 — CONFIRMED — PROVISIONAL governed historical metadata cadence for839–846 only

After verified checkpoint `e4c2be288c079ee14b79a6841c7fe1a38da5c905`, the founder explicitly approves exact [proposal v2](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/governed-eight-operation-historical-metadata-cadence.proposal-v2.md), SHA `01e56a3b431b781139d13d7feee174b8a69617b5b071d657eeefce4d78456174`; [independent review](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/governed-eight-operation-historical-metadata-cadence-proposal-independent-review.public.json), SHA `ff4da256abc8c23078498eaedaabb32f2a01e37d65a659e766af7e26f679dcd1`. [Direct founder directive](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-D094-historical-metadata-cadence-directive.md), SHA `40b01b48e7376abacf9af797fb5b28c8e43a0ab39257b2622f0c530dc55ae07b`; [approval receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-D094-historical-metadata-cadence-approval.public.json), SHA `228b5a4ac2aff01e20787f0793e399d73358b8bfc8a98b54da9ebd4a799a3536`. Exact document/hash/review match; no materially broader permission or newer conflicting canonical decision. **PROVISIONAL / TESTNET ONLY, logical governed839..846 ONLY**, same Program/Buffer/approved ELF/Squads4-of-6; no staking/economic/other-program/Mainnet inheritance.

Supersede ONLY D093's repeated complete OLD PUBLIC historical identity/lstat/inventory sweeps at intermediate pure SDK/WAL callbacks. The SAME private immutable one-original proof may defer those sweeps; retain FULL preoriginal historical bodies before fresh blockhash, complete metadata after BIND/before EACH admission RPC/immediately before native signing or controlled sending, and FULL preFINALIZED/cursor/RESULT/terminal/reopening audits. Preserved consumed old PUBLIC HOLD evidence may be historical; CURRENT new-original/unfinalized evidence/private custody cannot defer and any CURRENT role overrides history. Exact input/context/binding/isolation/failure latching remain; no cross-original/restart/caller/global/persisted proof, repair/promotion/replay/resign/resend/adoption or old-right renewal.

ALL CURRENT source/Node/artifact/account/authority/custody/WAL/financial/original/execution-integrity checks remain fresh at EVERY previously required boundary. Preserve actual blockhash validity, exact fees, durable at-most-once, UNKNOWN/HOLD, D093 receive3s/qualification2.9s and40remaining heights. No current-state/financial-security deferral or timing increase. Founder accepts delayed OLD metadata-corruption detection only, possibly after signing/sending at the next retained mandatory boundary.

Require minimal existing D093-client change; focused historical/current mutation, binding/isolation, callback-order/failure-latch tests with realistic retained history; independent security review. ONE distinct bounded zero-effect qualification must cover the CHANGED COMPLETE original and adequate real lifetime for signing/durability/final admission. Freshness PASS alone is insufficient. Independently justify a conservative additional pre-sign remaining-lifetime budget covering subsequent work, not merely40 heights or invented timing/height guarantees. If qualification FAILS STOP/report measured blocker; no further campaign/policy increase/unchanged-suite or completed-upload rerun. Policy approval is not implementation validation/qualification/live GO.

After PASS and exact independent execution GO, D087 permits DISTINCT fresh originals through existing-program Squads upgrade/finalized exact ProgramData/preserved custody-authorities-principal, then SEPARATELY reviewed real10SOL JitoSOL staking under existing PROVISIONAL rounding/unchanged staking security. Preserve A839 signed/consumed/HOLD/finality-feesUNKNOWN/5000reservation, all130000held,370000separate reserve,10SOLHWM/accepted economics and6m mission fee ceiling. Prospective minimum856native/859Ed/847send needs distinct-scope technical review, no silent old-cap/right renewal or spending increase. No new Program/reinitialization/funding/Mainnet/irreversible authority removal. Publish reviewed progress only on integration/piv1-testnet; main unchanged.

### D-095 — CONFIRMED — PROVISIONAL Testnet-only native durable nonce for governed839–846

After verified `f514da38ef6c0ecfc3fd811ec63d8da5ac4661ea`, the founder explicitly approves the narrowly bounded nonce exception in [the exact reviewed report](PIV1_D094_LIFETIME_REVIEW.md), SHA `cb07311e99bff44b26bfb9cb965aebdbc9961f77909e375daafa31b978a78432`; final independent review SHA `b9a092cb1721e852d5975458a1673358ed6e62b15041b6db30fe1acf9c530461`. [Exact direct directive](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-D095-durable-nonce-governance-directive.md), SHA `488c763b9969ae865eae1756c4c1620b81a28cb13e5f3cfe0fcda43fdd5decf3`; [durable receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-D095-durable-nonce-governance-approval.public.json), SHA `389b5b3534725f5c755059d3ad89fd83827feacdeaad911c01820fa50e30d0a4`. ID available; no newer conflicting decision. Full directive controls. Only eight logical Testnet governance operations839–846, SAME existing Program/approved Buffer/Squads4-of-6, eleven existing signature slots. No staking, economic, other-program or Mainnet inheritance.

Replace ONLY those eight operations' recent-blockhash lifetime/LVH/40-height predicates with exact freshly validated initialized System-owned nonce-account state/authority/value and nonce-specific original/recovery checks. Keep D093/D094 required historical/current/source/Node/artifact/custody/authority/financial/WAL/evidence checks, receive3.000s/complete qualification2.900s, native20s, exact message/signatures/non-null fee quote, durable at-most-once and all historical UNKNOWN/HOLDs. AdvanceNonceAccount MUST be first; retain exact reviewed trailing instructions/signers and signed-wire verification. Bind exact Squads CPI top-level index4 rather than3 and unchanged exact effects; no arbitrary-index oracle. Model nonce advancement/fees surviving later execution failure, not universal rollback.

Founder accepts signed nonce relayability beyond an offchain window and nonce/fee effects on later failure. An ambiguous original blocks nonce reuse/replacement/cancellation/automatic advancement until exact approved recovery establishes eligibility. No expiry inference from a window or changed nonce, automatic replay/resign/resend/adoption or consumed-right renewal. Preserve A839 and every earlier original/HOLD/reservation/evidence unchanged.

First check a suitable authorized existing account. If absent, evaluate at most ONE80-byte setup using existing G0 payer/base/authority, createWithSeed and no new keypair. Creation requires independently reviewed exact finite D087 scope, verified unused derived address/authority/wallet controls, fresh actual rent/fee/sufficient authorized G0 funds and its OWN valid recent blockhash/applicable unchanged setup security boundaries. Zero-lamport offline placeholder is not funding; protected principal/HWM/beneficiaries/reservations are excluded. No extra authority or unapproved funding. Setup availability/support/fit are not supplied by this approval.

Implement the smallest existing pinned SDK/checker/client/receipt variant, focused changed-path nonce/order/privilege/authority/mutation/stale-value/isolation/custody/financial/failure-fee/CPI/HOLD/recovery/WAL/at-most-once tests and independent review; reuse unchanged evidence. Verify current native nonce support on the actual Testnet endpoint. Require ONE distinct independently reviewed zero-effect COMPLETE qualification against an ACTUAL initialized nonce account, with no private signing/sending, before independent live GO. If a prerequisite fails, stop/report the exact blocker; no optimization campaign or further policy relaxation.

Current848native/848Ed/839sends remain actual; prospective857/860/848 totals including at most one setup are planning, NOT active rights. Independently review exact technical scope under D087 with6m fee ceiling unchanged, fresh exact quotes and separate reconciled nonce rent. Preserve4190000 confirmed fees/130000UNKNOWNheld/370000separate reserve/10SOLprincipal-HWM/all old originals;60000 planned new fees is not an onchain quote. After complete qualification and exact independent live GO use DISTINCT fresh originals for the eight operations, exact nonce/receipt/outcome verified before next; stop on ambiguity. Verify finalized complete ProgramData against approved798544ELF and preserved custody/authorities/recipients/balances/principal before separately reviewed unchanged-control10SOL JitoSOL staking. No repeated upload, new framework, unchanged suites, reinitialization, economics, Mainnet, authority removal or main publication. Publish reviewed checkpoints only to integration/piv1-testnet. Policy is not implementation validation, setup authority activation, qualification PASS or live GO.

### D-096 — CONFIRMED — PROVISIONAL one-time Testnet nonce-setup Node-body audit cadence

After verified `3ce67499f53468750ddc2f603768118853cc035e`, the founder explicitly approves [the exact one-file setup proposal](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/D095-one-time-setup-node-body-audit-cadence.proposal.md), SHA `a25ee0261c3b998f5974e1f7dcf033defbe57d11a6218ad3a38f608fad1abdfa`, independently reviewed at55747578. [Direct approval](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-D096-one-time-setup-node-cadence-directive.md), SHA `dc92a9853a298b8f186368f2d80e51d3c54e8b5c5b0b1121b093889a788ddc98`; [durable receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-D096-one-time-setup-node-cadence-approval.public.json), SHA `0429791b85b3bc817e35d3dc0040691ef0f382802a98ed55568221056191c019`. ID available; no newer conflict. Full exact proposal controls, PROVISIONAL / TESTNET ONLY.

ONLY the one-time setup of existing proposed nonce `5fnA8B9cCfCfMrzoZqZAPLZt7CM3gy6F2mh4LxKspeSd`, existing G0 payer/base/authority, unchanged425B createWithSeed+initialize message, SDK/backend/Store/provider/finalized commitment. At closed explicitly reviewed intermediate PURE already-loaded SDK/WAL callbacks, permit deferral ONLY of repeated BODY rehashing of `/home/jerem/.local/piv1-toolchains/node-v24.19.0-linux-x64/bin/node`, SHA `bc17c508ffeed0ec622934f9b7fa72f8e78da65350e63c3eceb56fa688aa5e12`,125989464B. Keep every callback and fresh complete Node identities before/after it, private immutable one-use preblockhash preparation-to-distinct-original proof bound to package/scope/namespace/template/source/Node identity, and permanent failure/reentry invalidation. No persisted/global/caller proof or cross-original reuse. Unknown boundaries take FULL path or refuse.

FULL Node body remains required before any NEW exec/spawn/SDK initialization/reload/code-load, immediately pre-native/pre-send, before FINALIZED/RESULT and at terminal/reopening. ALL other source bytes, ALL selected historical/HOLD/uncertain-original bodies, current controls/private custody/original/evidence/WAL/anchor, six coherent current accounts including Clock, fee/rent/authority/financial/security checks stay FULL at existing boundaries. Preserve ordinary1.000-second receive age/COMPLETE0.900 target,40heights/valid original recent blockhash/shared20-second native deadline, exact signatures and durable at-most-once/UNKNOWN-HOLD. No governance/staking/economic/Mainnet inheritance or D075/D092/D094 historical extension.

Founder accepts the exact disclosed delayed/transient metadata-invisible Node corruption and process/private-key-confidentiality risks; identities are not body evidence or runtime attestation, and later checks need not detect transient restore. No speedup/lifetime PASS follows from approval. Minimal existing-client change, ONE focused changed-path regression, independent review and credible whole-original headroom must precede ONE distinct caps0 COMPLETE qualification with its own fixed<=900s/no restart extension, full20s reservation, complete final send admission<=0.9s/40heights and conservative reviewed pre-sign budget. Only PASS plus exact independent live GO may activate at most ONE fresh setup original/1native/1Ed/1send, separately fixed<=900s/no retry. Fresh actual quotes/state must fit5000fee cap, historical1056640rent/1061640debit and995440000protected G0 residual; these figures are not current quotes or active rights. Preserve6m mission fee ceiling/4190000confirmedfees/130000held/370000separate/10SOLprincipal-HWM/all old originals and consumed scopes includingB/C. Prospective caps stay inactive. STOP on failure/ambiguity; no automatic optimization, further qualification, replay/resign/resend/adoption/nonce replacement or irreversible authority change. Setup receipt/actual nonce verification and separate COMPLETE D095 governance qualification remain mandatory before the existing upgrade. No live rights granted by policy recording alone; publish reviewed progress only on integration/piv1-testnet.

### D-097 — CONFIRMED — PROVISIONAL isolated one-time Testnet nonce bootstrap

On2026-11-03 Europe/Warsaw the founder explicitly authorizes ONE isolated setup of the previously selected G0-controlled System nonce, subject to independent review and exact admission gates. Exact [direct directive](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-D097-isolated-nonce-bootstrap-directive.md), SHA `7dbe23438b29990862306c4fb261cbba54d2c6ea023fbaa60481736e769316da`; durable [policy receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/founder-D097-isolated-nonce-bootstrap-approval.public.json), SHA `f36a1b8dd4fceba8b0d70ac45a43d3accfdfa2a401366e9bd69f49b1723a97d7`. Baseline `fb3a4dd42a5aa9d1d20c1218a91a72f5975c7254`; ID available, no newer conflicting decision. Full directive controls. This changes ONLY this one-time setup audit boundary; it does not waive D087/D093/D094/D095/D096 for PIV1 governance, custody, historical recovery or economic operations.

A small standalone reviewed procedure may avoid replaying the complete historical PIV1 evidence corpus at each intermediate setup callback. Use existing pinned SDK and authorized signing backend, existing G0 as payer/base/nonce authority, exact previously selected derived address after fresh derivation/absence verification; no new keypair/signer/Program or authority. ONLY exact CreateAccountWithSeed for80-byte System-owned nonce plus InitializeNonceAccount to G0, unchanged roles/privileges/data. No principal/beneficiary/vault/protected-fund access or transfer. Preserve all old originals/consumed scopes/HOLDs/reservations; no replay/adoption/replacement or ambiguity clearance. No automatic inheritance of governance audit exceptions.

Before effect authorization verify exact Testnet genesis/endpoint/G0 identity/derivation/absence, unsigned instructions/privileges, fresh actual rent/fee and available G0 cash excluding held obligations/reserves, successful five-account simulation with exact initialized poststate, required current live accounts/freshClock, exact original/blockhash, source/control/custody integrity and durable signed-original before at-most-once send. Retain ordinary setup1.000s receive/.900s complete qualification target, valid original and40remaining heights, shared20s signer limit, all original/isolation/financial/UNKNOWN-HOLD checks. No timing/height/commitment/signer relaxation is authorized. D096 remains only its exact Node-body exception; this directive does not silently extend that current-source exception.

Implement the minimum existing-client procedure; focused tests cover exact transaction/authority/address/funding/lifetime/malformed RPC/failure/ambiguous recovery, with independent security review. Require ONE distinct zero-effect COMPLETE whole-original qualification and independent live GO before at most ONE exact setup transaction in a fresh finite D087 scope. Fresh quotes must fit independently reviewed bounds; historical estimates are not current rights. On nonviable qualification STOP, no blind retry or relaxation. Verify finalized exact original receipt/nonce80/System owner/G0 authority/value/rent/actualfee; only afterward return to the separate initialized-nonce D095 qualification for eight Squads4-of-6 operations, then verified existing-program upgrade and separately reviewed staking.

Preserve836Writes/fullapprovedBuffer,4190000confirmedfees/130000UNKNOWN-held/370000separate reserve, unchanged6m mission ceiling and10SOLprincipal/HWM/allconsumedscopes. No Mainnet, reinitialization, newProgram/economicchange/irreversibleauthorityremoval or mainpublication. Policy approval is not implementation validation, qualificationPASS, liveGO, noncecreation or governance readiness. Publish reviewed progress only integration/piv1-testnet.

### D-098 — CONFIRMED — PROVISIONAL one initial Testnet stake five-account simulation boundary

After the D095 governance scope B completed normally, the founder explicitly approves [the exact one-stake proposal](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/post-upgrade-stake-preparation/one-stake-simulation-five-account-boundary.proposal.md), SHA `319d9303e5d6c2db645beb59c3dcac916ff99074545e2f94a67cadd5c5eed2ca`, independently reviewed at `7af2f61514b287150485a3c8f99d8f43e1e560956ec1e25c1ace12eec54f0d43`. Direct human answer: “Autoriser cette exception unique”; [durable directive](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/post-upgrade-stake-preparation/founder-D098-one-stake-simulation-directive.md), SHA `043096a8faea1a76572544d32aeb0047b50f5a0e9d553b9c30b493f915680022`; [policy receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/post-upgrade-stake-preparation/founder-D098-one-stake-simulation-approval.public.json), SHA `35f2c6a1c6c11f042d9008c00507629095740b9c407b8b18e13110a4c4e44893`. ID available; no newer conflict. Full exact proposal controls; policy approval alone is not implementation validation, qualification or live GO.

ONLY ONE initial10000000000-lamport ordinary-recenthash SOL-to-JitoSOL stake after independent actual upgrade verification. Request and fully compare five simulated rows: Config, pool, mint, principal_token and manager_fee_and_referrer. Omit direct simulated G0/principal_SOL/reserve poststates; retain exact source/message/compiled roles, fee and independently checked ordered pool/System-transfer/Token-MintTo CPI operands before effect, then FULL actual finalized receipt/readback of all14 existing postconditions. This inference is weaker than observing the omitted three writable poststates: unexpected SOL writes may first be detected AFTER effect, with no automatic undo/restoration guarantee. Six readonly simulation returns may be omitted only with exact compiled readonly privileges, runtime enforcement and unchanged full actual current/finalized checks.

Preserve the existing default-off PROVISIONAL virgin-sequence0 one-lamport quantization rule, conservative assets9999999999, principal/HWM/contribution10000000000 and no fictitious yield/Mainnet acceptance. Preserve full current19-role/protected-account union, actual sources/Node/controls/Clock/authority/custody/fee, durable original/WAL/at-most-once/signature/recovery and all UNKNOWN/HOLD protections. Ordinary receive1.000s/qualification<=0.900s,>=40remaining heights/valid original blockhash/shared20s native limit remain. No D093–D097 nonce/history/timing inheritance.

Finite separately reviewed scope:1native/1Ed/1send,fee<=10000,rent0,window<=300s,no replacement. Bind latest actual post-upgrade balances/counters; preserve130000UNKNOWN/HOLD,370000separate reserve, any new HOLD and unchanged6m mission fee ceiling. Unlimited virtual-AS with retained1GiB ownedRSS/swap,2GiB free, finite wall/output/reaping is a separate ordinary D087 resource compatibility projection requiring review/qualification, not another policy waiver. Minimal changed source/focused tests/independent review and ONE real complete qualification must precede a distinct exact live GO. Failed gate/ambiguity: STOP, no retry/replay/automatic replacement or optimization campaign. No funding/economic change/Mainnet/new Program/authority renunciation/consumed-scope renewal; publish integration only.

### D-099 — CONFIRMED — PROVISIONAL one initial Testnet stake using the existing native durable nonce

The founder directly approves the exact [one-stake nonce proposal](PIV1_D098_ONE_STAKE_DURABLE_NONCE_PROPOSAL.md), SHA `c50559a09e5a68b6a9cc19a502cd098aa3699834c56266e33ea3c82a280a67f2`, published at4664ab1498c56a9bfee7cf4fc6b47170cb02b8f1 and independently reviewed atdd44b9f591bde8b5591a3a665825cb94baef9324326ebf9069b6aa047dd4aede. Exact human answer: “Autoriser cette proposition précise”. [Direct directive](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/post-upgrade-stake-preparation/founder-D099-one-stake-nonce-directive.md), SHA `d4787e20f68fd22908c17a0fe56e60ccd53fa08c855d2502a37b3c2ad14dd1e6`; [durable approval receipt](/home/jerem/piv1-pilot-checkpoints/m5-standing-functional-lifecycle-20261031-a/post-upgrade-stake-preparation/founder-D099-one-stake-nonce-approval.public.json), SHA `69ab3ca8aa056ad4cd7417370ac7e470b937e442f7053fc8936eaa7dde505d8b`. No newer conflict; the full unchanged proposal controls. Policy approval is not implementation validation, qualification, active window or live GO.

ONLY ONE initial10000000000-lamport SOL→JitoSOL transaction on authenticated Solana Testnet, existing PIV1Program/G0/nonce5fnA8B9cCfCfMrzoZqZAPLZt7CM3gy6F2mh4LxKspeSd, initially verified currentvalue3bQDWu8bLzkXTtJWbjoRLCSYHJNjDfGnMyV7PMck412V/full80BdataSHAe9a9ae583c854284e48ea7c62c9e766ee435f5c069deb9d4f3ad2389b2c62248. Add exact native Advance FIRST, then existing compute/heap/stake ABI,19roles/10SOL/minimum-output policy; oneG0 signer, no newkey/profile/nonce/account/rent/funding. Replace ONLY recenthash/isBlockhashValid/LVH/40height predicates with fresh exact nonce account/state/owner/version/authority/value/data/fee/original binding at all corresponding boundaries. Preserve ordinary1s/qualification<=.9s/native20s, coherent current34-account/Clock/fee/Jito/custody/source/Node/history/WAL/durability/signature/at-most-once checks and all historicalHOLD. No D093–D097 audit/timing/history exception is inherited.

Retain all5economic simulation rows, strict CPIsemantic checks with outergroup2→3/stacks2-3-3/exactevent, simulation sigVerifyfalse/replaceRecentBlockhashfalse. Explicitly approve inference of the additional writable nonce simulated poststate from exact currentnative state/Advance/runtime/simulation success, with full actualnonce readback; this is a new one-stake exception, not an implicit D098 omission. All14actualeconomic closure checks,10SOLprincipal/HWM/actual conservative valuation/default-off PROVISIONAL virgin initial one-lamport rule/no fictitious yield remain. Unexpected nonce effects may be detected after effect without guaranteed undo.

The founder accepts signednonce lifetime beyond offchainexpiry and nonce+fee persistence on a later staking failure. Exact original receipt/status/fee/full economic rollback or success/noncepoststate must be verified; noncechange/nullstatus/missingreceipt/expiredscope never clearUNKNOWN. Freeze original,fee and potentially outstanding10SOL exposure on ambiguity; no other stake/nonceuse/cancel/standaloneadvance/resign/rebind/resend/replacement/adoption. No consumed grant/Store/proof/SDK/window is reused. A zeroeffect qualification may leave identical unsigned nonce-message bytes; distinctness requires new scoped custody/control/proof/current admission, not extra advancement.

Require minimal source changes, one focused changed-path suite/review and ONE distinct complete zeroeffect qualification (caps0; completefinaladmission<=.9s; unshortened native20 and conservativeVERIFY/resource budgets; full terminal closure). FailureSTOP. Only independentactualPASS then distinct exactliveGO underD087 can activate1native/1Ed/1send/fee<=10000/rent0/funding0/fixed<=300s/no renewal; finite read/output/resource caps and2GiBfree retained. Fees inside existing6m ceiling; preserve130000held/370000separate reserve/1056640lockednonce and every earlier original/consumed scope. Other economic operations and Mainnet are excluded; no program/reinitialization/recipient/economic acceptance/irreversible authority change.


### D-100 — CONFIRMED — PROVISIONAL one initial Testnet liquid preparation using the existing native nonce

On2026-11-07 Europe/Warsaw the founder explicitly approves the exact [one-liquid-preparation proposal](PIV1_D100_ONE_LIQUID_PREPARATION_DURABLE_NONCE_PROPOSAL.md), SHA `4ae070fd62a42ad6e0d1904e7904d61b3ea6ca6e67194e9c2294c3213143dd6b`, published ata676b886401030cdec8da356b280dfa56d17ff7f and independently reviewed atc112d0b3bdd1a1a94d1c121e6aecfe89336cb219e0a9697261d2c29f525a8eab. Direct [founder directive](/home/jerem/piv1-pilot-checkpoints/m5-D100-first-liquid-preparation-20261107-a/founder-D100-directive.md), SHA `f4cc65fbb10ea21122a69daa240bc05a6c0d9f7f0d29965fe93349412e30f5d1`; [durable approval](/home/jerem/piv1-pilot-checkpoints/m5-D100-first-liquid-preparation-20261107-a/founder-D100-approval.public.json), SHA `db4b6afc7c1e88eb943be771951e3c8115445348429733627753670f48c8fd4d`. No later conflicting decision; exact proposal and direct approval control. Policy approval is not implementation validation, qualification or live GO.

ONLY ONE intended initial liquid-fundedPIV1PD01 on authenticated SolanaTestnet, existingProgram/G0/nonce5fnA8B9cCfCfMrzoZqZAPLZt7CM3gy6F2mh4LxKspeSd/currentFFAKu4wPGyBtj94uudRAfwt5LqeiSZsaQeJ47uq9XJP9/full80B SHA8e3ee7d9317b4fd59db91cc1fd19aed7c9ff0c3bb39493b20a1fe065fb17fce4. Fresh nonce eligibility is mandatory; no automatic adoption. AdvanceFIRST/threeunchangedComputeBudget/exact9-bytePIV1PD01/31keys/oneG0signature/1166legacywire; CPIouter3→4. Replace only this operation's recenthash/isValid/LVH/40height predicates with exact currentnative nonce/original binding; add37thRecentBlockhashes currentaccount with explicit boundednative body predicates. Retain1s receive/.9qualificationtarget/unshortened20s native/full current source-Node-artifact/history/held/WAL/custody/financial/original/signature/at-most-once gates. No inherited governance/history cadence exception. Full7simulated economic-payer-plus-nonce rows via2x5/samewire/samebank/replaceRecentBlockhashFALSE; no D098 omittedSOL or D099 inferrednonce exception. Full actual economic/nonce receipt and poststate checks remain required; simulated/finalized successor hashes may differ bybank.

Founder explicitly accepts signednonce validity beyond the technicalwindow and possible unintended later eligible state/different economic allocations. No on-chain amount/sequence/expiry guarantee is created; admission5SOL and frozen expected outputs are client gates, not hard late-inclusion bounds. Existing program/economic rules/principal-HWM/rent/actualvaluation/nowithdrawal custody protections stay unchanged. At both admissions require exactinitialIdle/sequence0/protected10SOLHWM/historical7454364674Jito/recognizedpending5SOL/zero priorcarry/currentrecipients and financial model. Any observed economic effect different from that exact scope, ambiguous outcome or failed gate causes evidence-preservingHOLD/STOP; fees and nonce can persist on execution failure. Freeze original/nonce/affectedpending-carry-round exposure; no replay/resign/rebind/resend/replacement/adoption/automatic cancellation/advance or later local lifecycle action. Old consumed scopes/UNKNOWN-HOLD remain immutable, including realA5000 and its fees/finality/SIGKILL uncertainty.

Authorize minimal dedicated implementation, focused changed-path tests and independent security review, then ONE distinct zero-effect whole-original qualification (caps0/bothCOMPLETE admissions<=.9s/full20s/conservativeVERIFY-durability/full terminal audits). Only independentactualPASS and separateexactliveGO underD087 can activate1native/1Ed25519/1send/fee<=10000/rent0/funding0/fixed<=300s/no renewal, within existing6mfee ceiling/resources/2GiBfree. Preserve4260000confirmedfees/135000UNKNOWN-HOLD/370000separatereserve/1056640lockednonce/1645000unallocatedfee pool and protected10SOLHWM. No program/economicrule/governance/newaccount/wallet/funding/cleanup/Mainnet/main publication. STOP after this singlepreparation; settlement/pendingintegration/staking/anotherdistribution require their own reviewed scope and lifetime authority.


### D-101 — CONFIRMED — PROVISIONAL practical Testnet functional testing

The founder directly and explicitly authorizes a simplified workflow for NEW functional tests on the existing PIV1 Solana Testnet Program, accounts, destinations and authorized wallet. Exact [directive](/home/jerem/piv1-pilot-checkpoints/m5-practical-functional-tests-20261107-a/founder-practical-testnet-directive.md), SHA `51dae9777765ddd69e2e8379fd632eaa6c4106b8b6d618f95c38cc013a0d03af`; [durable approval](/home/jerem/piv1-pilot-checkpoints/m5-practical-functional-tests-20261107-a/founder-practical-testnet-approval.public.json). Source baseline1e06ea6; ID available and no later conflicting decision. This is explicit new PROVISIONAL / TESTNET ONLY security/workflow authority, not a retrospective rewrite or renewal of D100 or any consumed scope. D087 continues for the functional lifecycle.

For newly scoped functional transactions, supersede conflicting requirements for repeated independent approvals, full historical/source re-audits per callback, whole37-account equality against unrelated historical openings, multiple paired simulations, zero-effect whole-original qualification, artificial signing reservations and custom1-second/.9-second/40-height admission gates. Normal APR rollover and externally funded non-economic public program accounts must not block new tests. Use the existing pinned client/dependencies, actual PIV1 instructions, recent blockhash captured immediately before signing/sending (durable nonce only with justification), standard preflight, ONE send per fresh original and finalized receipt/current-state reconciliation before the next dependent operation. No blind resend or replacement of an uncertain transaction. No new deployment/testing framework.

Retain authenticated correct Testnet genesis, SAME existing Program ID and approved deployed binary, verified accounts/destinations/privileges, actual principal/HWM/contribution/custody/valuation/economic rules, bounded Testnet fees/funds, G0-only private-key protection and durable signed originals/send intent/receipts. Preserve4260000historicalconfirmedfees/135000UNKNOWN-HOLD/370000separate reserve/1056640lockednonce/1645000unallocatedfee pool and existing6mfee ceiling; initial tests use<=10000fee per transaction, zero new funding/rent/accounts. New operation reservations and genuinely incurred fees are recorded separately; old uncertainty is never released by missing evidence. Existing10SOLHWM/5SOLrecognizedpending and all historical signatures/scopes remain preserved until actual lawful economic transitions.

Proceed preparation→settlement→pending integration→staking→later withdrawal tests only according to preceding actual finalized results and protocol eligibility; no fictitious yield, normal depositor withdrawal or accepted Mainnet economic change. A real program rejection warrants investigation/minimal correction within existing authority; this decision does NOT approve a new program deployment/upgrade. Stop and retain uncertainty when a result is ambiguous. No Mainnet, wallet/authority change, irreversible governance or new program deployment without separate explicit approval. M4/public readiness and final acceptance remain unwaived; integration publication only, main unchanged.


### D-102 — CONFIRMED — PROVISIONAL one Testnet settlement compute upgrade and functional continuation

Direct explicit founder approval of [the exact bounded proposal](PIV1_D101_SETTLEMENT_COMPUTE_UPGRADE_PROPOSAL.md), SHA11baa7d536f4c2fb5fe7b38fab38a1a02c81c5ec1b3ff0609dd27afaed1a4987. Exact directive and approval receipt: `/home/jerem/piv1-pilot-checkpoints/m5-practical-functional-tests-20261107-a/D102-upgrade/founder-directive.md` and `approval.public.json`. Baseline05d5c03; ID free/no later conflicting decision. Additional to D087/D101, which remain intact; no consumed scope is renewed.

Authorize only source94e3da29 /798352-byte ELF9e07c307 already reviewed and captured-SBF PASS694052CU, SAME existing Testnet Program GAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux, existing G0 and Squads6guardians/4-of-6. Exact genesis4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY. Up to3100000000 additional lamports from FREE public Testnet faucets into G0 only; ONE deterministic Buffer DAj9dFJFhfRDowM5BSmpcto3kERpSPD4C7YpLvbW2en1/seed d101-settlement-cu-v1/rent<=4100000000, required Buffer G0→existing Vault0 handover, exact uploaded/deployed bytes, no ProgramData extension/new Program/wallet. Mission fee ceiling10000000; new scope fees<=4300000, each<=10000; <=860send attempts/864native/864Ed25519. Fresh sufficiency and actual verified balances remain mandatory; insufficient free funding means STOP, never purchase/use another wallet/PIV1 principal-pending-escrow.

Use D101 practical recent-blockhash/immediate-sign/preflight/one-send/reconcile workflow, no repeated qualifications/historical audit campaign/artificial delay/new framework. After finalized same-Program upgrade, construct ONE NEW settlement (never old refused original); reconcile accepted relative NET floors/actual receipts/HWM, not hardcoded local reference outcomes. Then pending integration/subsequent staking only after preceding finalized verified effects. No routine founder approval for those ordinary authorized operations. Preserve4265000fees/135000oldHOLD/370000reserve/1056640lockednonce, all original/evidence/consumed records and protected capital. Stop on actual failure, ambiguity, unauthorized effect, insufficient funds or cap exhaustion; never blind resend. No unrelated source/economics/Mainnet/irreversible authority removal/history rewrite. Publish integration only, main unchanged.


### D-103 — CONFIRMED — One Source-to-G0 Testnet operational funding amendment

Direct explicit founder instruction, retained at `/home/jerem/piv1-pilot-checkpoints/m5-practical-functional-tests-20261107-a/D103-source-funding/founder-directive.md` and approval.public.json; baseline9aec13f, next ID available. Amend ONLY D102's faucet-only source restriction for ONE transfer from existing Source4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna to existingG0BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT. Total additional funding remains<=3100000000 after deducting any new faucet credits; transfer only necessary verified shortfall. Source pays separately accounted fee<=10000; one new native/Ed signature and one send, recent blockhash/standard preflight/finalized receipt reconciliation, no blind retry. Exact Testnet genesis/System owner/key control/fresh balances/known Source reservations/no competing same-intent transfer must pass. Use existing Source signing infrastructure without new/copied/exported keys; preserve recorded Source floor259000005000 and all known holds. External operational funding is never PIV1 principal, contribution, income or yield.

After finalized sufficient G0 credit, resume D102 exact newBuffer/9e07ELF/SAMEProgram/existingSquads4of6 upgrade/fullbytes verification, then ONE fresh settlement with accepted NET floors and actual finalized HWM/custody reconciliation, followed by dependent integration/staking under D101. D102 rent/fee/count ceilings unchanged except this separately accounted funding transfer/fee; no routine founder reapproval, old original reuse, qualification campaign or artificial delay. Preserve existing capital/HWM10SOL/pending5SOL/escrow/135000HOLD/370000reserve/nonce and all historical evidence/scopes. Stop for actual failure/uncertainty/unauthorized effect/insufficiency. No Mainnet/new wallet/Program/unrelated authority/cleanup/main publication.

Actual D103 original finalized once at461499959/signature2KJeRL88hqtZCAVimJ2z94AbKMkkGMQS6CTEWWi5ms1e8AcAcd5fEQKeHP51Myw2QDF4SxNtXMRkHqbddtvsmb2e,3079670000funding/5000Sourcefee. ONE-send right consumed. The later whole-upgrade rent quote exposed6502400shortfall; the linked OPEN count proposal is not approved by D103 and renews no right. See canonical pilot checkpoint for exact receipt and next bounded decision.


### D-104 — CONFIRMED — One bounded Source funding complement within unchanged cap

Explicit human reply “Autoriser ce complément borné” approves ONLY proposal `PIV1_D103_FUNDING_COUNT_AMENDMENT_PROPOSAL.md`, SHA8af995f708b78e3f0cd85baa91a070dfa7da71ce87f4c2176ecd356eb25c4eb3. Receipt at `/home/jerem/piv1-pilot-checkpoints/m5-practical-functional-tests-20261107-a/D104-funding-complement/founder-approval.public.json`; ID available/no later conflict. ONE additional fresh Source→sameG0 transfer of actual verified complete-upgrade shortfall, current6502400, maximum20330000 remaining in unchanged cumulative3100000000. Sourcefee<=10000 separately/1native/1Ed/1send; preserve known Sourcefloor259000005000, all oldholds, exact Testnet/destinations/standard preflight/finality/no blind retry. D103 original stays finalized/consumed, no replay or renewed right. D102 deployment/fees/rent/counts/economics and D101 practical workflow remain unchanged. After finalized sufficiency continue authorized same-Program upgrade/NET settlement/dependent functional tests without routine approval. No Mainnet/newwallet/cleanup/unrelated authority.

### D-105 — CONFIRMED — PROVISIONAL exact pending-integration compute upgrade and operational funding

Direct human founder approval of [the exact proposal](PIV1_PENDING_INTEGRATION_COMPUTE_UPGRADE_PROPOSAL.md), SHA25649dbc8038d5127cc1be6e068105c5500fcf5f7c40b1b0d86e281c9c177f707ad, from verified b383080/integration/piv1-testnet. ID available/no later conflict. Directive/approval/fixed activation retained at `/home/jerem/piv1-pilot-checkpoints/m5-practical-functional-tests-20261107-a/D105-integration-upgrade/`. D101 practical workflow remains binding; D102/D103/D104 and all historical originals/HOLDs stay consumed and unchanged.

Only source83eae5669b49c5c5583bfdd64942ceb00302e4ecc54f5a65b261eafd48d519dd/800216-byte ELF85b6fd0be8265d159c78b6cd1195a89c06d592856c8885547c24306233a98584, SAME existing Program/ProgramData/G0/Source/Squads six guardians4-of-6. ONE distinct deterministic Buffer2UcoRXfknn7Wnmxg92WkQ6CugFvpfYrzwSrKVHUMLY5r/seed d101-integration-cu-v1, up to838canonicalWrites/batches<=100, required Buffer handover to unchanged Vault0, ONE governed upgrade without ProgramData extension, ONE fresh pending integration. Exact approved resource/rent/two-hour window preserved, no implicit renewal.

ONE new Source4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna→existingG0BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT actual-shortfall transfer<=20216520, feeSource<=10000,1native/1Ed/1send, cumulative additional operational funding<=3106388920. Refresh quotes/balances/known reservations/control/no competing same intent; deduct new credits, never double fund or use PIVprincipal/pending/escrow/KIF. EXTERNAL OPERATIONAL FUNDING only, existing secure signing route, no new/copied keys. G0newfees<=4300000/848sends/851native-Ed, missionconfirmedfees<=12830000; old135000UNKNOWN-HOLD/370000reserve/1056640nonce rent and known Sourcefloor remain.

Use fresh distinct originals/recent blockhash/immediate signing/standard preflight/one send/finalized exact receipts and state reconciliation. No repeated old upload, preparation, beneficiary settlement, initial deposit/stake, tests or historical qualifications. Stop on real failure, ambiguity, unauthorized effect or exceeded budget; original-signature-only observation, never blind retry/replacement. After exact deployed bytes/authorities, fresh integration must recalculate eligible real state and preserve full contribution/HWM/Jito custody. Only after finalized reconciled integration continue the next separately scoped D101 eligible principal staking test under unchanged normal rules; no routine reapproval. No Mainnet/new Program/wallet/economic rule/unrelated authority/cleanup/main publication.

### D-106 — CONFIRMED — Founder-authorized main publication of the current Testnet implementation and results

2026-11-07, the founder explicitly requests updating GitHub main with the existing Testnet work. Verified starting main `8e757252fbc9d87eb8975e70547819b5772bfb3a` is an ancestor of integration `70aa091eb9c5a5c74301451d55403b06560fbdf9` (138 commits ahead, no main-only commits); next decision ID is free. Authorize one normal fast-forward publication of that reviewed integration history plus this bounded documentation/publication checkpoint. Refresh the root/program/CLI/test README entry points to the already verified active ELF, actual finalized lifecycle results and remaining withdrawal eligibility; preserve historical entries and their scopes.

Reuse retained source-bound reviews/tests/receipts. Perform targeted new-history/content/secret/generated-file and hook/CI checks plus separate documentation/publication review; no unchanged tests, builds, historical audit campaign or chain observation is required. Preserve every failed/consumed original, UNKNOWN/HOLD, existing fees/reserves/custody/economic rule and all evidence. Private keys/configuration and large external operational artifacts remain outside Git. Publication may not force-push, rewrite history, tag/release, change protected Task2.3 `3677fee97e3617ee65e2828d222008ba0952bb3e` or publish unrelated work. Continue development on `integration/piv1-testnet`; this is not standing authority for future main publication.

This decision grants no new signing, transfer, funding, deployment, authority change, Mainnet operation, economic acceptance, M4 waiver or public readiness. Existing D087/D101 authority and exact consumed D102–D105 scopes remain unchanged. Current Testnet state is finalized settlement/integration/strict restaking with HWM15000045712, Jito11181318975/native21, Idle/yield0; delayed withdrawal is NOT eligible before cadence1794878819 and its current genuine-yield/source/rent/HWM conditions. Actual final local/remote commits are verified after publication and retained in the external publication receipt and Git refs.

### D-107 — CONFIRMED — Hybrid distribution liquidity direction; permissionless price admission OPEN

Direct founder directive dated2026-11-08 Europe/Warsaw, exact attachment SHA256 `15024289bde4cfa71cdeaa1ccdb690d9290dd055ece080548e8f3ef45f4bd299`, retained with approval/baseline in `/home/jerem/piv1-pilot-checkpoints/hybrid-liquidity-phasea-20261108-a/`. Next ID free; no conflicting newer decision found. Verified main advanced normally to `86c24a1e95b72b48d358f8a81eee38705b03cac7` via the founder's concept-first documentation publication; preserve it and integration58e1d2f. Dedicated development branch `codex/piv1-hybrid-liquidity` starts from that latest main without source/deployment changes or history rewrite.

CONFIRMED product requirement, PROVISIONAL switching threshold: compute actual missing SOL after existing eligible pending contribution/carry funding. Zero uses liquid preparation; `0<shortfall<1500000000` uses Jupiter; `shortfall>=1500000000` uses the existing delayed route. Equality is delayed; no old accepted equality conflict was found. P006's exclusion is superseded only for the new small distribution path. P013/P023 are extended as described above; P014, P017–P024 and P026 retain principal/HWM/official Jito valuation, full contribution recognition, percentages, floors/dust, external network fees, atomic payment and dynamic delayed technical protections. Existing direct staking and delayed code are preserved. Explicitly REJECT any additional permanent economic SOL buffer/replenishment/repayment scheme; technical refundable rent remains separate.

Founder accepts actual DEX costs reducing only outgoing beneficiary value, while rejecting arbitrary spending, zero output, malicious routing/theft, principal erosion or compound impairment. No new fixed percentage has been approved. Phase A [design and one exact missing decision](PIV1_HYBRID_LIQUIDITY_DESIGN.md) selects an atomic bounded staged-custody preparation/swap with truthful separate receipts and existing later settlement/integration. **OPEN:** a noncaller-controlled minimum actual SOL output relative to the exact official-book debit of spent JitoSOL. Principal protection plus positive output does not protect beneficiary yield from adverse-price extraction. The proposed minimum-return formula has no selected/approved value; API defaults and the old1bps Jito guard are not that authority. As required by directive sections3/8, stop before Phase B pending this material economic/security choice; no restrictive zero-loss alternative is silently substituted.

Research uses current V2 Router `/build`, not assumed legacy V1. A read-only API probe returned ExactIn/JUP6 raw instructions; the same address on Testnet finalized461860990 is System-owned/nonexecutable, not a router deployment. No genuine Testnet Jupiter swap is currently available through that identity; local real-router/AMM validation and public-chain gaps must be explicit. No Mainnet RPC/private input/signing/send, new framework, program change/build/Buffer/migration/funding/deployment or main publication occurs in this scope. A later exact reviewed same-Program upgrade through existing genuine Squads4of6 requires explicit founder approval. All old evidence, consumed originals/scopes,135000HOLD/370000reserve/1056640nonce rent/12785000confirmedfees remain preserved; M4/public readiness and final economic acceptance remain separate.

### D-108 — CONFIRMED — Five-percent combined realized swap-loss ceiling and local hybrid implementation

Direct founder approval dated 2026-11-08, exact attachment SHA256 `001d6c9ce54aa93a0e793f631dbc5f3bd9092d0a02c423b8930af1c7ae28b0ba`, retained in `/home/jerem/piv1-pilot-checkpoints/hybrid-liquidity-phaseb-20261108-a/`. D108 was available; no later conflicting decision found. Starting branch `codex/piv1-hybrid-liquidity`, verified HEAD `546d6daf5b52ccae46655d3889527a988c06de4a`. D107's Phase A price question is resolved; its original discussion remains historical.

Maximum TOTAL realized loss is 5% (500 bps), minimum retained official book value 95% (9500 bps), including actual DEX fees, price impact and slippage together. The unapproved earlier 1% recommendation is not policy. At one authenticated official Jito valuation, compute `D = book(U_before) - book(U_before - actual_spent_units)` and actual native swap output `A`, excluding rent/refunds/prefunds/contributions/unrelated credits. Enforce `0 < D <= eligible_shortfall` and `A >= ceil(D * 9500 / 10000)` with checked wide arithmetic. This is a maximum, not a deduction or target; use actual better execution. No caller, administrator, quote or router minimum can weaken it. Preserve protected principal/HWM/compound, full contribution recognition, relative NET allocations, conservative dust and external network fees.

D107 shortfall routing remains exact: zero liquid, positive below 1500000000 Jupiter, equality/greater delayed. No permanent liquidity buffer. Authorize minimal local implementation, focused HOST/SBF/Bank validation and independently reviewed exact candidate/deployment proposal. Bounded transient custody, canonical isolated SwapAuthority, restricted exact router/accounts/mints, actual post-CPI receipts, WSOL/rent reconciliation and atomic funded preparation remain required. Bad route/price/output/unwrap must roll back without opening a round or advancing cadence. Existing liquid/settlement/integration/delayed behavior must remain correct.

No repeat historical qualifications or unchanged suites. Distinguish host mocks, authentic local router/AMM execution and public-chain execution; Phase A's nonexecutable Testnet router limitation remains. No new live Buffer, Source funding, state migration, upgrade/governed signature, Mainnet transaction/deployment or main publication before its exact separate approval. Preserve active ELF, existing identities/Squads genuine 4-of-6, all historical consumed scopes/HOLDs and existing fees/reserves. No professional audit, full lifecycle readiness or final Mainnet acceptance is inferred.

### D-109 — CONFIRMED — Exact hybrid Testnet upgrade and Idle round migration

Direct founder approval dated2026-11-08, attachment SHA256 `5d0a0483b85b6e3ab1d3d5275d71622397a43b3a5a7ad02284e4677ceefd5adb`, retained with exact approval in `/home/jerem/piv1-pilot-checkpoints/hybrid-testnet-upgrade-20261108-a/`. D109 is the next available ID, no later conflicting decision found. Approves the exact proposal465b5659953f98f0492e74636a35b6bc08da675980cd283f66932f937b8a1d03 at82448dc76df401c4f3dd68f350acef9519b8dff8 oncodex/piv1-hybrid-liquidity: source index89505ba1/882256-byte ELF047c819b, unchanged Testnet genesis/Program/ProgramData/Vault0/identities and genuine six-guardian/4-of-6 Squads. Reuse completed source/runtime/client tests and authentic LOCAL router evidence; no changed artifact/source silently inherits this approval.

Authorize ONE actual-shortfall Source4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna→G0BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT transfer<=428093240, Sourcefee<=10000/1signature/1send, cumulative operational funding<=3534482160. Deduct new credits, preserve Sourcefloor259000005000/other reservations, verify no competing unresolved intent, use existing protected signer only. Classify EXTERNAL_OPERATIONAL_FUNDING, never PIV income/contribution. ONE G0→existingOperationalSOL top-up<=167640 for exact migration-rent shortfall only. No PIV principal/pending/escrow/KIF funding.

Authorize ONE seeded LoaderBuffer49rXYA8MJe3MYcyK3kKWoCmHd3m62wnRWHChkURdWrLg/seed d108-hybrid-v1/space882293/rent<=4482698680,923fresh canonicalWrites<=956bytes each, at most100Writes per batch, complete exact readback; Buffer-only handover to existingVault0; seven real Squads operations/four actual approvals and ONE sameProgram upgrade. No ProgramData extension: verify exact882256ELF+10096zero tail, unchangedauthority/economic state, actual Buffer closure/refund only toG0. TwoSquads accounts rent<=6502400. Then ONE fresh PIV1MR02 in-place unpausedIdle891→924B migration, exactrent<=167640, Config/completedsummary/cadence/recipients/liabilities/contribution/principal/HWM preserved. STOP after finalized reconciliation; this is not a distribution.

Finite newG0fees<=4700000 (single-signer<=5000/two-signer<=10000), Sourcefee<=10000 separately, missionconfirmedfees<=17495000; G0floor2805240;934G0paid sends/937native-Ed signatures, Source+1 =>935sends/938signatures aggregate. Oneactivation-fixed<=2h window, no restart renewal; one writer, existing pinned clients/toolchains,<=1GiB new artifacts and>=2GiB free plusheadroom. Preserve135000UNKNOWN-HOLD/370000separate reserve/1056640nonce rent/all old originals/scopes and12785000historicalfees; no consumed scope renewed. Refresh actual balances/rents/authority/Idle/absentBuffer/multisig/newPDAs before effects; stop on actual error, uncertainty, unauthorized change or exhausted bounds.

Use D101 immediate recent-blockhash signing/standardpreflight/one send, durable original/sendintent/receipt and finalized dependent-state reconciliation. Bounded original-only public receipt/status reads may resolve RPC visibility; no blind resign/resend/replacement/adoption. No repeated approvals/unchanged tests/historical qualification campaign/new launcher/artificial signing delays. Public Testnet Jupiter nonexecutable/Manifest absence remains a separate availability limit, not permission to deploy substitutes, create fake liquidity or claim local execution as public finality. No swap/LUT/transient swap accounts/preparation/settlement/deposit/staking in this scope. Preserve D107/D108 economics, active principal/HWM and every historical decision/evidence. No Mainnet/newwallet/Program/unrelatedauthority/removal/economic redesign/cleanup/main publication. Publish reviewed actual progress only tocodex/piv1-hybrid-liquidity; main unchanged.

**D109 execution annotation — 2026-11-08 UTC (authority unchanged):** ONE Source funding original FINALIZED/reconciled at461899328,428093240lamports/5000fee; signature `32WfJKHiGuQ29kEnAyCaWvRgwhe2DRaJTDn747SBm1YTNhxypNbPDR9fprd5yFvLY7tXKRXgN4CyALZ4icxRETrV`. Source334997556647/G04496873960; cumulative funding3534482160 consumed. G0 upload stopped atG0_LOCATOR_PIN before profile/key/native/send: new-client851→937 cap replacement mistyped an embedded SHA, actual locator matches old proven pin. 0G0signatures/sends/fees/0Writes; no Buffer/topup/upgrade/migration. Parent once/failed clients/original review and all receipts remain preserved; no corrected retry. Fixed02:11:40.249–04:11:40.249UTC activation is not renewed. Mission fees12790000/old135000HOLD/370000reserve/1056640nonce unchanged. Corrected distinct technical continuation must preserve already consumed funding and exact original deadline/cumulative budgets; this annotation grants no fresh window or rights. See top canonical checkpoint and E/post-stop-pin-diagnosis.public.json.

**D109 explicit corrective-continuation amendment — 2026-11-08 UTC:** founder attachmentSHA`3fad09a3c704a459de7b0f0f6ee64bbacedce231ee9b01db76a3740c6fc34739` authorizes distinct corrected upload/governance clients and completion of ONLY remaining funded D109 operations. Restore exact authenticated locatorSHA24cb…a948515c8124c5ca158e; preserve failed clients/once/stop/review/funding, caps937signatures934sends4700000G0fees/17495000missionfees/all rents. Source funding allowance3534482160 is consumed: zero further Source key access/sign/send/funding; current G04496873960. Use remaining original02:11:40.249–04:11:40.249UTC window if still valid at first corrective effect. ONLY if already expired before that effect, founder explicitly authorizes ONE distinct fixed<=2h corrective window anchored after correction/review/current-state checks; old window remains immutable and no further automatic extension exists. Conditional replacement is NOT used at this checkpoint. No new budgets, second Buffer, different artifact, additional upgrade, economic/authority/Mainnet/main rights. Existing approval is now explicit authority to correct/review/resume, not a replay of the stopped invocation. Preserve all original/HOLD records; stop after reconciledV2migration or material failure.

**D109 completion annotation — 2026-11-08 UTC (no new authority):** corrective clients/regression/focusedGO27b6d579 completed all remaining operations by03:11:27.032UTC inside original fixed window; conditional replacement unused. No Source key/sign/send/funding in continuation. 923Writes/full882256B047c819b Buffer verified; genuine4of6/index6 SAMEProgram upgrade signature`3gVWB74psxoQFNxuqK91hFdagrisBkJayp9S8SPmA9hpSh8jWUvebpj6MKv2V8DEAzUazPEZLZvegKQdX7tm8YBn` FINALIZED461913732, exactELF+10096zero tail/Vault0 preserved; Bufferclosed/4482698680refundtoG0. ONE migration signature`3ikA1efPNUE3qLK3Qtj7uNPZ4reJQ47CoPxxC3KxwitWw6fPbBTSQPTznoZKBRg7EeoiWPgqQHuEbUFDh6iRbfqY` FINALIZED461913750, IdleV2/924B/167640rent, protected economics/Config/completedsummary/cadence unchanged. G0fees4685000/934sends937signatures consumed, missionfees17475000/G04485518920,135000HOLD/370000reserve/1056640nonce retained. G0unusedfee15000/missionheadroom20000 grants no new send/signature/window. All D109 Buffer/upgrade/migration rights consumed; STOP after completion. No public swap, new lifecycle operation, Mainnet or main publication. Original failed clients/reviews/once/Sourcefunding/evidence remain preserved; no old operation may be replayed.

### D-110 — CONFIRMED — ONE standalone earned Testnet KIF claim

Explicit founder directiveSHA**65ca02dd733d5e32bef50fa3a54d34eb5e83e5666460ca1a0c1d632b9ea647b1**, retained at `/home/jerem/piv1-pilot-checkpoints/earned-kif-claim-20261108-a/founder-directive.md`; next available ID, no conflict. Authorizes ONE fresh `claim_kif` on existing TestnetGAjHRaC3XM98SoRoFy5B8P2ypTS1ndf1UPhXmjWgtPux/active047c819b ELF/genesis4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY. Exact reward9rKTQVnstMQygjZhzenRX7pemRQaGMUN1nEWFxPTpUBL, revision0/index0, earned4688/claimed0/claimable4688, G0BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT as guardian signer/payer/destination. Payment4688 MUST pass actual program, not a manual vault transfer.

Distinct maximum1native invocation/1Ed25519 signature/1send/5000G0fee, zero funding/newaccounts/rent/nonce/Sourcekey access. Missionfees17475000before/ceiling17495000 unchanged; no D109 rights/windows renewed. Existing G0keyfunction and claim implementation/evidence reused; new fresh blockhash/standardpreflight/immediate send-once/durable original/receipt/exact finalized state reconciliation. Technical execution window fixed10minutes at activation, no renewal; read-only original confirmation may finish later. Check current Program/entitlement/backing/funds/no competing unresolved same-intent; already finalized means reconcile ALREADY COMPLETED without another signature/send. Material mismatch/error/ambiguity means STOP/HOLD, no blind resend/resign/replacement or automatic program change.

Require actual4688KIF→G0, selected/globalclaimable liability0, selected/globalclaimed4688, earned/carry/other guardian records unchanged, KIF rent floor preserved. Expected G0net-312 at5000fee. Preserve HWM15000045712/principalJito11181318975/native21/pending/escrow/V2round/summary/cadence/recipients/governance/Operational and135000UNKNOWN-HOLD/370000reserve/1056640nonce rent/all old evidence. No irrelevant historical equality on Jito/Jupiter; no fresh availability investigation, unchanged suite, build/upgrade/migration/framework. STOP after this claim and documentation-only existing M4/M5 gap inventory, publish only codex/piv1-hybrid-liquidity. No additional transaction, Mainnet pilot/signing, new funding/distribution, authority/economic change/cleanup/main publication.

**D110 completion annotation — 2026-11-08 UTC (no new authority):** ONE fresh claim signature`2emMHuiJx2zBNoZ9CMxoZweSiJHybW57P8zH7iJ692Ne6Km6WTrZ84pQh4Zr7AUTgzhLyF7REzoDSQsL4XD33rd5` FINALIZED461930048, exact4688KIF→earnedG0/5000fee/71731actualCU,1native/1Ed/1send; scope consumed and process stopped. KIFliability/guardianclaimable0, bothclaimed4688/earned4688 unchanged/carry0/source650240rent; G04485518608/net-312. HWM15000045712/Jito11181318975/native21/pending/escrow/IdleV2/summary/cadence/governance/otherguardianrecords unchanged. Missionfees17480000/ceiling17495000/headroom15000,135000HOLD/370000reserve/1056640nonce retained/no new uncertainty. No Source key/funding/newaccounts/rent/nonce/othertransaction/Mainnet/main. E retains original/receipt/before-after/client/reviews/focusedtest; existing M4/M5 gaps consolidated in readiness register without waiver or new execution authority. STOP; any next case is a distinct scope, never a replay.

### D-111 — CONFIRMED — Bounded same-round recovery implementation; no live authority

Founder approval SHA256`fa368101e14a8173443acf6746acd0bfa30d3c38f4b2bae5d938f66ad8eab502`, retained at `/home/jerem/piv1-pilot-checkpoints/recovery-implementation-20261108-a/founder-approval.md`, explicitly approves the three recommendations in§6 of the unchanged proposal atd5ecbe56c3be2e507c9fc7c3e212cde64d5e99b6/SHA0bde439042adfe5322ccd34c1eca8168057a3bcac45bd54db60a2f9cdbf2770d. Next available ID verified. This is PROVISIONAL / TESTNET-development policy, not accepted Mainnet economics. Production-source implementation, focused local tests/builds and independent review are authorized; zero publicRPC/private keys/signatures/submissions/funding/Buffer/deployment/live migration or governance.

For the SAME frozen round, actual authenticated cumulative cooldown loss reduces only still-conditional outgoing under the checked loss-aware NET formula; deduct exactly once, preserve gross/relative NET weights/recipients/HWM/compound/dust/full pending contribution/old earned KIF+ownership/carry/frozen eligibility/rent/cooldown-reward classification. Exact observed-loss acknowledgement, loss<=frozen outgoing and positive SUM of actual floored allocations required. D108500bps remains SWAP-ONLY: a >5% conditional outgoing reduction is permitted only for the exact separately governed incident with all protected-value gates; no future discretionary loss allowance. Real deficits remain deficits.

Implement unpaused permissionless collection of existing canonical initiated legs only, actual inactivity/fixed escrow+rent return, remainingRecoveryRequired; no new leg/burn/target/route/payout/reward. New exact current6-guardian/4-of-6 Squads recovery action must bind Program/round/sequence/generation/frozen snapshot/cumulative loss/counters/escrow/destination and cannot override solvency. Resume only toEscrowFunded with complete target/all legs collected, or WithdrawalActive for positive unassigned remainder after all existing legs collected, feasible current canonical source, full-target residual plus pending replacement and positive actual funded NET. No future proceeds as cash. Resume transfers no principal/beneficiary funds. Every new incident, including unchanged numeric loss, invalidates old approvals via a new generation.

Implement bounded V3 receipt and versioned completed recovery history; retain factual flags/losses and exact approving action across Idle, no authority reuse next round. Keep V1/V2 decoding/paths compatible. Explicit governed V2Idle or valid V2Recovery migration preserves legacy body/custody/rights/sequence/recipients/preparation timestamp, initializes existing incident UNRESOLVED, and never itself resumes. Determine actual ABI/layout/rent/auth locally; no live migration granted.

Exclude cancellation/Idle reset/HWM haircut/loss erasure/arbitrary edits/guardian withdrawal/redirected recipients/compensation credits/refunds/debt/buffer/emergencyfee or contributions-as-repair. Failed gates remain blocked indefinitely if necessary. Later explicit PIV decisions supersede initial HTFP global context2026-08-03; keep that founder-supplied reference unchanged OUTSIDE publicGit. Reuse pinned HOST/SBF/Bank, fresh post-CPI receipts and exact accounting; perform focused source/authority/migration/runtime review. No stopped M4 operation/draft retry or waiver.

After local qualification, publish exact source/ELF/layout/resource evidence and ONE minimal SAMEProgram Testnet upgrade/migration proposal requiring separate exact founder approval. Do not execute it. Preserve all completed operations/originals/HOLDs/135000reserved UNKNOWN/370000separate reserve/1056640nonce rent/17480000confirmed fees/15000headroom; main and deployed bytes/state unchanged. Publish reviewed development only oncodex/piv1-hybrid-liquidity.

**D111 local completion annotation — 2026-11-08 UTC (no new authority):** V3 code and exact governed collection/resume/migration locally validated; see [implementation/evidence](PIV1_BOUNDED_RECOVERY_IMPLEMENTATION.md). Final952664B ELFfd53a813/source-indexee4e0607; actual large-list local Bank full lifecycle/immature/refusal/rollback and authentic local hybrid regression PASS. Five new state/codec tests/ten handler cases/default-feature refusal and affected regressions; current6/4 governance and full pending/HWM/earned KIF preserved. Same-invocation runtime-readonly hash reuse and streaming codecs avoid redundant work without removing initial full or writable/HOST/fresh metadata checks. Local synthetic evidence is not public execution/Mainnet acceptance/M4 waiver. ONE [candidate installation proposal](PIV1_RECOVERY_V3_TESTNET_UPGRADE_PROPOSAL.md) remains UNAPPROVED; current ProgramData requires60312B extension. No RPC/key/sign/send/funding/Buffer/deployment/live migration; all old authorizations, failures/HOLDs/reserves preserved. STOP at this boundary.

### D-112 — CONFIRMED — Exact D111 Testnet installation and governed Idle V3 migration

Founder directiveSHA256`23d6ca9fc2433518eee042076abef65f21fa1449cfabc3f3c56b12217b9385f6`, retained at `/home/jerem/piv1-pilot-checkpoints/recovery-testnet-installation-20261108-a/founder-approval.md`, approves the unchanged installation proposal at60b65f005b56b51cfe1894d5e3861d1e329d8cae. D111 remains local-only; all old execution/funding originals remain consumed. PROVISIONAL / SOLANA TESTNET ONLY. Exact79-input source-indexee4e0607/952664B ELFfd53a813; SAME Program/ProgramData/Vault0/six guardians/four votes and deterministic BufferA2bcpT2WigxUxoVBqZ7zUwaii9B1XNLhKm4FKBajPuJn/seed`d111-recovery-v3`. No rebuild or feature change.

BEFORE any funding/Buffer, establish the actual supported60312B extension and complete two-action upgrade/migration path within all caps. Actual Agave4.4.0 native top-level ExtendProgram tag6, PD0W/Program1W/System2RO/G0payer3WS, is confirmed by unsigned public simulation2670CU; Vault0 remains authority. Extend is excluded from CPI. Reconcile its exact rent/old ELF/zero append/slot, then execute the governed upgrade in a strictly later slot. Two fresh genuine4of6 Squads actions: same-Program exact upgrade, then separate PIV1MR03 bound to complete current924B IdleV2 body, externalG0rentpayer,1199B IdleV3/preserved prefix exceptversion/empty appended receipts. Wrong current lifecycle or unsupported completion means STOP before funding; no authority transfer workaround.

Authorize at most ONE conditional Source4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna→G0BUuuNvicRKF4ZFEUH4iS8xGzhAKQca3ou4U1s4NaBYoT actual shortfall≤700000000lamports, Sourcefee≤10000/one invocation/signature/send; cumulativeoperationalfunding≤4234482160 including interveningfunding. Preserve knownSourcefloor259000005000/reservations; no transfer if sufficient. Classify EXTERNAL OPERATIONAL FUNDING only. Peak cash must include locked Buffer+extension+governance/round rents, fees and existing wallet floors; never count future refunds or separate nonce rent as cash.

Caps: Buffer4840371320/PDextension306384960/roundextension1397000/twoSquadssets25000000/aggregatecapital5173153280lamports; G0newfees6000000/missionconfirmedfees23490000 including separateSourcefee. Maximum997canonicalWrites/1014G0submissions/1024native+1024Ed25519signatures, plus at mostSource1. One fixed≤4h window anchored only after preparation/review/fresh opening, no automatic renewal;≥2GiBfree+512MiBheadroom/newliveevidence≤256MiB. D101 freshconfirmedblockhash/immediatesigning/standardpreflight/one submission/durableoriginal/finalizedreceipt+actualstate reconciliation. Bounded status/receipt retries only; ambiguity stops without replay/resign/resend/replacement. Complete-Squads transaction privileges/payer propagation and preflight must pass, not just inner construction.

Preserve HWM15000045712/Jito11181318975/historicalnative21/pending+escrow0/claimedKIFhistory/cadence, subject to fresh lawful observation, not overwrite. Keep135000historicalHOLD/370000separatereserve/1056640noncerent/all consumed scopes and stopped M4 reservation. STOP after reconciled upgrade+IdleV3 migration; no recovery/resumption/distribution/swap/staking/contribution/extra funding/nonce/Mainnet/authorityremoval/main publication. Local/public recovery/partialBank/router/readiness gaps remain explicit. Publish only codex/piv1-hybrid-liquidity.

**D112 completion annotation — 2026-11-08 UTC (no new authority):** all authorized operations FINALIZED/reconciled by17:06:00.821UTC, one fixed4h activation/OSflock/once normal0 and consumed. [Exact public receipts/state/accounting](PIV1_D112_INSTALLATION_RESULT.public.json): Source676545312/5000fee, cumulativefunding4211027472;997Writes/full952664B fd53 Buffer; native60312Bextension306384960rent, authority preserved; genuine4votes/index7sameProgram upgrade5qfgea7m… FINALIZED462144383; Bufferclosed/full4840371320refundG0; SECOND4votes/index8MR03 hb3SCd… FINALIZED462144467/780936CU,924→1199B IdleV3, exactprefixexceptversion/zero appendedreceipts/1397000externalG0rent. HWM15000045712/Jito11181318975/native21/zero pending+escrow/KIFclaimable0/claimed4688/completedsummary/cadence preserved. G0fees5100000/1014sends1020signatures consumed, Source1each, missionfees22585000/headroom905000, G04832920880;135000HOLD/370000reserve/1056640nonce unchanged/no new UNKNOWN. Actualcapital5164414360/netafterrefund324043040 within caps. No rebuild/unchangedsuite/Mainnet/main/lifecycle/recovery/nonce/authoritychange/cleanup. STOP after installation; no headroom or unexpired timestamp renews consumed rights. Public Recovery/Jupiter/partialBank/M4/readiness limitations remain.

### D-113 — CONFIRMED — Narrow preferred-source partition exception

On 19 November 2026 the founder approved the exact
[preferred-source rule](PIV1_PROVISIONAL_PREFERRED_PARTITION.md) for integration
and production qualification. The approval covers an already fixed delayed
withdrawal target when its mandatory preferred source's maximum fill would
strand a nonzero remainder below the effective leg minimum. The program can
derive the first input as the remaining target minus that minimum only after
authenticating a distinct Active alternate that pinned SPL currently gates.
The exact projected and observed first split must exhaust the preference for
that alternate. The alternate must pass its current floor and be able to
fill the entire remainder. The existing round-floor, fee, slippage, HWM,
useful-leg and exact receipt checks apply. Two ordinary rents must be funded.

Normal initiations keep maximum fill and the existing accounts. The exception
uses one optional trailing read-only, nonsigner alternate Stake account,
with the alternate row verified on chain. Instruction data, stored layouts,
economic obligations, preparation, custody and the authority model retain
their existing contracts. Each leg uses a separate transaction, with fresh
authenticated state for the continuation.

The approval covers local integration and qualification of the exact combined
candidate. A live upgrade, Mainnet deployment and release-readiness disposition
require their own scope.

### D-114 — CONFIRMED — Bounded governed recovery required for production admission

The founder requires a qualified D-111-style recovery path with genuine four-of-six
Squads execution before production admission. Preserve the HWM, frozen recipients,
full contribution recognition, earned KIF, original rent accounting and one-time
recognition of actual loss. Governance cannot override a real coverage deficit.
The provisional Testnet initial-rounding concession is excluded from the future
production profile.

Exact release qualification remains open. The release must bind the actual program,
accounts, dependencies and client, and establish the eligible `EscrowFunded` and
ordinary partial `WithdrawalActive` recovery branches. The recovery quote uses the
ordinary Active-source contract. This decision establishes the admission requirement and
preserves the existing implementation and paused qualification scope.
[Source and evidence limits](PIV1_2026_11_19_TESTNET_BUILD.md#bounded-recovery-before-production-admission)

### D-115 — CONFIRMED — KIF activity, initial participation and production liquidity boundary

On 19 November 2026 the founder confirmed normal KIF rules from the start,
including while the founder controls the initial guardian keys. K-003, K-008
and K-009 govern those keys and every zero-active period. The protected
principal receives the floored half of the current eligible KIF pool plus
approved prior carry when no guardian is active. The remainder carries forward.
The acronym's expansion remains OPEN under K-011.

**HISTORICAL for the first production release under D-116.** A successful FOR or AGAINST vote on PIV1 governance qualifies under this earlier decision
irrespective of threshold, subsequent rejection, or execution. An individual
vote must be authenticated in the proper period. The current heartbeat handler
can record the same guardian's activity in a transaction containing the vote.
Standalone historical vote credit remains OPEN where the proposal state supplies
only vote addresses and aggregate status timestamps. See the [activity
specification](PIV1_MASTER_SPEC.md#112-activity).

The currently selected production routing boundary remains 1,500,000,000
lamports of actual eligible outgoing shortfall. At equality and above, use
the delayed route subject to its dynamic minimum and ordinary admissibility
checks. The D-107 bounded swap applies to a positive shortfall below the
boundary. Zero shortfall uses liquid funding.

### D-116 — CONFIRMED — Heartbeat-only KIF and six-member governance participation

On 22 November 2026 the founder selected the existing authenticated signed
`guardian_heartbeat` as the sole KIF activity action for the first production
release. It marks only its signing guardian in the current Clock-derived
2,592,000-second period, from the existing configuration anchor. Distributions
retain the recorded activity and membership present at their snapshot. A
governance vote grants no KIF activity. There is no monthly proposal or vote
obligation. This supersedes D-115's standalone-vote credit requirement for
the first release. The prior unsigned vote-plus-heartbeat client experiment
is historical and outside that release.

Normal KIF applies from initialization. Allocation weights, rounding, carry,
zero-active treatment, rotation and existing individual claim rights remain
in force. The earned guardian may use the isolated `claim_kif` path during a
global pause. The existing heartbeat and claim implementations are reused.

The founder's governance goal is to let each of the six current guardians
initiate a legitimate proposal, vote FOR or AGAINST, and execute once native
and action-specific checks permit. Retain Squads Vault 0, four of six
approvals and no mandatory public timelock. Proposals address actual actions,
such as an upgrade, emergency pause, recipient update, guardian rotation
or an approved recovery operation. The working recommendation is to retain
native proposal behavior without a mandatory frequency limit or fixed
voting duration. Any added on-chain frequency rule, deadline, authority or
permission change remains OPEN. This decision authorizes no configuration
transaction, member change or authority operation.

### CONFIRMED — Permanent technical storage and first contribution

Authenticated permanent storage funding is a technical reserve. Ordinary
received SOL retains its existing economic classification. A rent reduction
leaves recorded principal, yield, pending contributions and other obligations
unchanged. Fresh governed Config V2 records the actual technical funding for
each of the five permanent SOL vaults. A permissionless independent sponsor may
pay only a positive exact difference to the authenticated runtime minimum. The
sponsor receives no refund, governance or withdrawal rights. The protocol holds
an affected financial operation while higher rent remains uncovered.

The first contribution is externally acquired official JitoSOL admitted through
`PIV1DJ01` and integrated through `PIV1IB01` after the governed fresh-genesis
sequence reaches Idle V3. The admitted units determine the opening book value
at the authenticated pool mark, independently of purchase expense. Strict
protection of historical value and HWM applies to later in-program SOL
conversions. The exact candidate passed the retained local qualification. An
existing Testnet Config V1 import, public installation and production
admission remain separately scoped. [Candidate and evidence](PIV1_RENT_V2_CANDIDATE.md)
