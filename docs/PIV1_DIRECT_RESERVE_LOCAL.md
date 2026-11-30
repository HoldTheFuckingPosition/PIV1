# Direct SOL reserve withdrawal for small PIV1 distributions

**Historical local sBPFv0 qualification.** SIMD-0500 required an sBPFv3 rebuild for the public upgrade. The sBPFv3 qualification and subsequent public result supersede the prospective execution plan below. [Revised build and budget](PIV1_DIRECT_RESERVE_TESTNET.md) · [Finalized public receipts](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md)

30 November 2026, Europe/Warsaw. The founder selected the replacement route. The founder approved 15 basis points for this public Testnet trial, including the Jito withdrawal fee and integer rounding on the exact historical book debit. The locally tested ELF already enforces this limit.

## Candidate and return points

| Item | Verified value |
| --- | --- |
| Qualified strict V2 source | `c7914950242ac07927eed38a5e1dc3cf2e5f13a8`, released in [PR 2](https://github.com/HoldTheFuckingPosition/PIV1/pull/2) |
| Qualified public V2 ELF | 967,696 bytes, SHA-256 `2ea454e9eac013bab063651c6691bf1cf84fad3e5d3e0b67375f2603e4138109` |
| Local implementation | `codex/piv1-direct-reserve`, `a58d4d00fac7142379900a231e94e0824a4130bf` |
| Local stripped ELF | **919,416 bytes**, SHA-256 `859efe8991a1c6e202dbde790aa44df44b7022fb12b280689fa0babe7710ae36`. It fits the installed allocation with 48,280 bytes to spare. |
| Founder checkout | Original checkout, branch `codex/piv1-hybrid-liquidity`, HEAD `ecdca44935a157144c441e7ab04072329a8bbd12`. The locally recorded remote-tracking tip was three commits ahead. |
| Local WIP return point | `local/return-before-jito-reserve` at `12daf036e1fa4ac8e3b5a7c2de9c14613f9b296a`, tree `5768b98fc3997a7f2acca4fa84719261396ade03` |
| Local worktree | Isolated `codex/piv1-direct-reserve` checkout |

A temporary Git index captured the 26 modified tracked files and 42 nonignored untracked files. The tracked changes cover repository guidance, delayed withdrawal, accounting, clients, tests and checkpoints. The untracked set comprises 39 repository skill files, two offline client files and one public evidence JSON. Each return-point blob matched the corresponding local file. The founder index had no staged changes. The snapshot excluded ignored files and used filename, file-type and targeted secret-content checks. The original HEAD and protected `3677fee` reference were preserved. The snapshot commit can be checked out separately to recover the work. The local development branch starts directly at the reviewed V2 source. The public evidence-only successor is `1677a16` and the historical merge is `0a46df9`.

## On-chain rule

Pending eligible SOL funds outgoing obligations first, then eligible carry. The difference determines the route. At zero, `PIV1PD01` uses liquid funding. For a positive gap below 1,500,000,000 lamports, `PIV1RS01` invokes the official SPL Stake Pool's protected `WithdrawSolWithSlippage`. At equality and above, `PIV1PW01` applies the existing delayed source, rent, fee, cadence and dynamic-minimum checks.

The new instruction contains only its selector and version. PIV1 derives the largest historical token debit fitting the shortfall at the authenticated pool ratio. The principal token authority signs inside the program. The only SOL destination is the canonical distribution escrow. SPL receives the exact expected net output as its minimum. The program verifies the actual reserve and escrow lamport deltas, the source debit, manager credit, mint burn, pool totals and all supplied account records before committing the round. Protected principal and compound must be covered at the opening and resulting ratios. The cost falls on outgoing value under the existing net settlement rule.

An insufficient spendable reserve returns 6076 before the first transfer or successful preparation. The reserve keeps the larger of its stored stake rent reserve and its live rent floor. No round, clock or earned right changes. A later payer can retry on fresh accounts. Wrong identities, unsupported withdrawal authority, stale pool epoch, invalid fees, insufficient collateral and an excessive total cost remain refusals. A failed transaction on a public cluster could still charge its external payer a network fee.

The previous DEX instruction is retired. Existing open receipts retain their original wire format and minimum. On a new direct round the exact post-fee SPL receipt is mandatory. Validation of frozen direct receipts uses immutable receipt arithmetic independently of future admission caps. The candidate keeps Config, round and escrow layouts. Settlement, integration, KIF ownership, Squads and depositor withdrawals use their existing rules.

## Local proof

The locked SBF build used Anza platform-tools v1.54 with `--no-default-features --features testnet-bounded-recovery,testnet-direct-reserve-prototype`. Strict initial principal conversion stayed enabled. The local Agave 4.2.0 Bank executed that exact stripped candidate, the captured Testnet Stake Pool, Stake and legacy Token images, the isolated public PIV1 address and its derived PDAs. Synthetic starting balances, a controlled Clock, generated in-memory fee payers and a seeded address lookup table made repeated cases possible. Each outer transaction underwent signature verification. The nested SPL burn and fee transfer exercised the genuine PIV signer. [Local metrics and public observations](evidence/piv1-direct-reserve/local-and-testnet-reads.json)

| Actual Bank shortfall | Pool fee | Escrow credit | Total cost in lamports | Prepare CU | Settle CU | Integrate CU | Total CU |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,113 | 10 bps | 4,108 | 5 | 691,313 | 746,668 | 610,243 | 2,048,224 |
| 1,000,000 | 8 bps | 999,200 | 800 | 693,045 | 748,130 | 611,481 | 2,052,656 |
| 40,000,000 after a contribution | 8 bps | 39,968,000 | 32,000 | 692,443 | 748,754 | 611,573 | 2,052,770 |
| 50,000,000 after reserve refill alone | 8 bps | 49,960,000 | 40,000 | 692,414 | 748,695 | 611,534 | 2,052,643 |
| 1,499,999,999 | 8 bps | 1,498,799,999 | 1,200,000 | 692,431 | 748,732 | 611,559 | 2,052,722 |

The total covers three successful transactions. Contributions, reserve refills and deliberate refusals are separate. The small-cost case used the observed Testnet ratio on a synthetic PIV position. The other four cases used a 1:1 ratio. The Bank scope comprised 12 route scenarios and two previously opened round versions.

- Zero shortfall used liquid preparation with zero token debit. Exactly 1,500,000,000 selected delayed preparation. Its unfunded rent check refused first, then admission used 1,046,785 CU after the fixture funded the required rents.
- The underfunded reserve left the complete economic accounts, frozen-right fields and cadence byte-identical. A different payer completed the same 50,000,000-lamport gap after a reserve refill. A separate 10,000,000-lamport contribution during the wait reduced the gap from 50,000,000 to 40,000,000. Integration credited the full 1,570,000,000 lamports of accumulated pending contributions in that case.
- In the prolonged wait the pool recognized additional yield before preparation. The new gap crossed the threshold, the direct instruction refused, and delayed preparation succeeded at 1,046,769 CU.
- The Bank checked the actual HTFP and team credits, KIF vault and guardian debt, retained prior earned KIF, permanent compound, HWM, cumulative contributions and final Idle state. Repeated preparation, settlement and post-completion attempts preserved the economic state. Separate stored V2 and V3 DEX receipts with a 4% historical loss settled and integrated with their original rights.
- Adverse cases covered excessive fees (6077), stale valuation (6046), substituted reserve (6107), missing principal custody (6050) and the retired DEX selector. The fee and stale-pool cases still refused after replenishment. The largest packet in the local test was 343 bytes using its lookup table. The offline client encoded non-ALT RS01 packets of 1,191 and 1,224 bytes for shared and distinct fee receivers.

The source-level regressions passed 128 checks with the original strict recovery feature profile. An additional 73 checks with both candidate features covered the library, liquidity routing, ordinary preparation and the selected delayed threshold regression. Another 48 candidate-profile checks covered KIF, guardians and Squads authentication. All six offline client tests passed with Node v24.19.0 and the pinned web3.js 1.98.4. These counts overlap across build profiles. The legacy V1 fixtures that open tiny delayed rounds require the historical feature profile. Running those fixtures unchanged with the new routing rule produced the expected small-shortfall refusal in setup. The Bank exercised the candidate's delayed admission and actual settlement through its normal entry points.

Initial runs also exposed three stale test assumptions. Two repricing fixtures physically funded the five permanent vaults but omitted the corresponding V2 technical funding entries. One KIF test labeled Config version 2 invalid. The test fixtures now model the recorded top-ups and use an unsupported version for that rejection. The isolated execution retained the original failed logs. The official program autofixer requested no further pass. Two medium arithmetic advisories concern widening a u64 to u128 and multiplying by a constant no greater than 10,000. The products fit in u128. A separate source review checked the CPI, frozen-receipt validation, pre-CPI borrows, routing and the unsigned client.

## Cost decision

The prototype admits a fresh withdrawal only when the published fee rate and the measured total book cost are each within **15 bps**. The exact integer inequality is `10,000 × (historical book debit − actual reserve-only SOL credit) ≤ 15 × historical book debit`. The book debit is the difference between the full historical position valued before and after the spent units at one unchanged ratio. SPL rounds its fee in token units upward and floors the SOL redemption. PIV1 spends inside the original gap. It never increases the historical debit to gross up the payment.

At the observed official fee of 10 bps, 15 bps allows 5 bps for quantization. The real Bank result on a 4,113-lamport debit cost 5 lamports, approximately 12.16 bps. A 10-bps total cap would reject that case. At the same public ratio, a 100-lamport debit would credit 99 and cost 1 lamport, exceeding 15 bps. Such dust waits for a safely sized operation. The limit has no absolute lamport exception or caller override. The external network fee belongs to the payer. It is excluded from both protected principal and this reserve-cost calculation. The founder approved this limit for the isolated Testnet trial.

## Public Testnet trial proposal

**CONFIRMED founder authority for this isolated Testnet trial.** KW is the confirmed funding source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`. The operational ceiling is 2,382,831,075 Testnet lamports. The following is an upgrade and one functional trial of the exact ELF above. The public observations describe the already-installed V2. Public execution and public CU of the prototype remain unverified.

At finalized slot 470639714, Testnet genesis was `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`. The executable was `FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR`, with ProgramData `Fr7sxef6YNEbN5k35tV3PCtG6r6CtNRY4MPNFsX2atVZ`. The installed 967,696-byte image matched the qualified V2. Its authority was Squads Vault 0 `7h92e5jpcFZSTqtpyUJzKMfA5jVkG6scaMk7dUKXSsbJ`. Multisig `2fAMcdsTDRbtoGfqhAM5zf4crQFaQFjWPJ5f23UqmeE5` had six members, threshold four and last transaction index two.

| Public input | Observed value |
| --- | --- |
| Official executable, pool and mint | `SPoo1Ku8WFXoNDMHPsrGSTSG1Y47rzgn41SLUNakuHy`, `Jito4APyf642JPZPx3hGc6WWJ8zPKtRbRs4P815Awbb`, `J1toso1uCk3RLmjorhTtrVwY9HJ7X8V9yYac6Y7kGCPn` |
| Reserve and escrow | `CzKqc9cs4XpyG6y4peQgk3vBjPyqhktmfqaMuMBCXCqm` → `52BVZnmcPXhRdFP1hM3crkAe2AwRQP6DiGPJFrYYLzUA` |
| Reserve and floor | 4,385,117,083,557 gross, 2,282,880 protected, 4,385,114,800,677 lamports available |
| Pool valuation | Total 4,475,028,630,821. Recorded and minted supply 3,335,403,244,837. Pool and Clock epoch 1102. SOL withdrawal fee 1/1,000, no optional withdrawal authority. |
| PIV1 instance | Config V2, unpaused, round V3 Idle. Historical position 111,804,320 units, HWM 149,999,999 lamports, genuine gross yield 5,111, pending and carry zero. Computed shortfall 4,113, expected escrow credit 4,108. |
| External payments | The configured HTFP and team destinations each held their then-current rent floor of 329,600 lamports. The three functional transactions would cost the payer 15,000 lamports at the observed network rate, more than that snapshot's gross yield. |

The retained dependency comparison matched all three public executable payloads at slot 470640067. Recheck the official address list and executable hashes before any future signing. [Jito deployed programs](https://www.jito.network/docs/jitosol/jitosol-liquid-staking/security/deployed-programs/) · [SPL Stake Pool protected instruction](https://docs.rs/spl-stake-pool/2.0.3/spl_stake_pool/instruction/enum.StakePoolInstruction.html#variant.WithdrawSolWithSlippage)

### Operations and maximum budget to approve

1. Approve the 15-bps hypothesis and this exact binary or rebuild and review a new package if the policy changes. Proposed window is four hours starting at explicit activation. Read one fresh finalized context for genesis, Loader ProgramData and authority, Squads membership and next index, Config and round, canonical custody/destinations and their rent, Clock, pool/withdraw PDA, manager, validator list, mint and reserve. Recompute fee, spendable reserve, principal coverage, actual shortfall, fee payers and rents. A changed binding or unaffordable cap ends the trial before signing.
2. Use the existing isolated writer `5PBQruUvUg9DrMJ1onM8iM2BXxPcqjRZYmfY9Gbb6DnP`, governance/functional fee payer `GyG1L1eUUpPdawicQdg6cafLBZNGNYLGbWgFud3aEpgb` and the proposed operational funding source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`. Both payers held 329,600 at slot 470642184. Only if approved, fund their verified shortfalls once from that source, preserving both floors. Keep these operational funds separate from PIV custody.
3. Create one Loader Buffer with the writer as base and seed `piv1-rs-859efe8991a1c6e202dbde79`. Derived address `2im98N3ohcKgbNF7p4zxRu9eL7SbXugasaUmKo7XqPVE` was absent at slot 470642184. Upload 962 contiguous writes of up to 956 bytes, with 700 bytes in the last write. Verify every byte and the full hash before assigning **only this temporary Buffer** to the existing Vault 0. This proposal preserves the permanent upgrade authority.
4. Create one new VaultTransaction and proposal for Loader Upgrade, four separate guardian approvals and one execute. The proposed index is 3, transaction PDA `FnRjGBXNq1ShUNncMhwBpbxFiiB6DCwNLFp1uiTviBhJ` and proposal PDA `96n9BLQdb3cMtEvAfzepk3FzZcQJLz1CVUrfC6XfSZz6`. Stop on index drift. Limit the vault action to this program, ProgramData, Buffer and original writer as exact rent spill. Verify finalized ELF, zero padding, authority, Buffer closure/refund and all protected accounts. The existing program allocation accommodates this binary without extension or account migration.
5. On genuinely eligible fresh state, use one RS01 original, read the finalized debit and escrow credit, then one SD01 and one IP01. Verify exact recipient payments, new and prior KIF entitlements, HWM, full pending integration, Idle and cadence. The on-chain gross debit cannot exceed 1,499,999,999 lamports or available eligible yield. Maximum per-trial reserve cost under that outer bound is 2,249,999 lamports. The snapshot estimate is 5 lamports. A zero, large, stale or unavailable route stops this proposed direct-only public trial. No artificial reserve refill, yield, contribution or receiver funding is included.
6. Use a fresh blockhash, standard preflight, a packet at most 1,232 bytes, one durable original and one send per operation. Request at most 1.4M CU, 256 KiB heap and 8 MiB loaded data for a functional message. Review the actual finalized receipt before the next operation. Any uncertainty, expiry, failed preflight or failed operation stops dependent work. Reconcile UNKNOWN/HOLD by the original signature. Stop on window expiry with the verified cursor, remaining balances and authority. Buffer close/retry, new signatures and replacement packages require their own scope.

| Testnet operational budget | Maximum lamports |
| --- | ---: |
| Refundable Loader Buffer rent, RPC quote for 919,453 data bytes | 2,367,921,075 |
| New Squads transaction and proposal rents combined, verify exact serialization before signing | 10,000,000 |
| Fees for at most 975 originals and 982 signatures at 5,000 each, zero CU price | 4,910,000 |
| **Peak incremental operational debit, before any Buffer refund** | **2,382,831,075** |

At those caps the writer could need up to 2,372,741,075 additional lamports. The governance/functional fee payer could need up to 10,085,000. The optional funding original costs its source at most 5,000. The three functional fees are included in the total. Fresh exact unsigned governance and functional messages, packet sizes, fee quotes and Squads rents must fit these numbers before activation. The public path has not been rehearsed with the candidate installed. No principal-funded transaction fees, new permanent authority, Mainnet action is in this proposal. The founder authorized GitHub publication of the tested source and sanitized evidence after the public cycle succeeds.

M4 is **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. The founder waived this gate and its exact technical scope remains unverified. M4 was not rerun. The separate D-114 dossier remains paused. M5 global readiness and final acceptance remain open. The local evidence in this archive predates public trial execution.
