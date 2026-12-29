# PIV1 rounding and direct initialization

This historical record and its commands apply to the [28 December tree](https://github.com/HoldTheFuckingPosition/PIV1/tree/d2f809065f0e5d08770df3780dfd688000d17bc0). See the [current release](PIV1_RELEASE.md) for the replacement image, direct limit and build commands. SP02 and direct Config V2 / Idle V3 initialization remain supported.

## Public Testnet on 28 December 2026

**Verified on Solana Testnet.** Four of six Squads member keys approved the upgrade. Execution finalized at slot 481619232. The vault completed one liquid-funded cycle and returned to Idle V3. The signer covered 1 lamport of rounding on the full position. Placement preserved the book value and high-water mark at 1,150,005,289 lamports. Direct Config V2 and Idle V3 initialization passed in an isolated Agave Bank. The existing vault was never reinitialized.

A clean checkout of [source commit 04cf2b9](https://github.com/HoldTheFuckingPosition/PIV1/commit/04cf2b90105590fdf8e8c56fe93a9affe23d6fd9) reproduced the 916,744-byte sBPFv3 ELF with SHA-256 `32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d`. The two Testnet build features, lockfiles and program authority are unchanged. The SHA-256 of the reviewed 35-path patch against the base below is `4b5d0b41ac2bedbc3f4a47451fea29c75113d7f1009507c4d4dc8cccc21a4c88`. The follow-up commit changes release documentation only.

### In-place upgrade

The [program](https://explorer.solana.com/address/FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR?cluster=testnet) and [ProgramData](https://explorer.solana.com/address/Fr7sxef6YNEbN5k35tV3PCtG6r6CtNRY4MPNFsX2atVZ?cluster=testnet) remained under [Squads Vault 0](https://explorer.solana.com/address/7h92e5jpcFZSTqtpyUJzKMfA5jVkG6scaMk7dUKXSsbJ?cluster=testnet). The 23 observed accounts matched the earlier copy before upload. The Loader accepted the exact extension in simulation at slot 481605582. After [Buffer creation](https://explorer.solana.com/tx/43xJPX9gw78YAyE7iFdRCUxmbmEZbTrQPNb2JsbziwQ8o8NvHHTt9kgvbHCsn1Wo3meVachyPEJeMXEBfk79HFj9?cluster=testnet) and [959 finalized writes](https://explorer.solana.com/tx/4DdbeSfjiVAMKHZRxMTQQfnK6p2LRjw2VhT2z9pFmMX6cMtT9Y3de6cfGxGdyTxXkrE5MGvCt2rcDHsiB2oE7e5p?cluster=testnet), readback at slot 481618324 verified the entire ELF. The [Buffer authority](https://explorer.solana.com/tx/3HB47gnUbjVNri23m59vToJGkvgNm3ogoLm19QcSf85PxLdpKvCfebiefGPndsmsAiw94wAyGw37vps5KbihnHhN?cluster=testnet) moved to Vault 0. The [top-level extension](https://explorer.solana.com/tx/2CCvFfa1fpEgsqujxGwyoPEShFQyTdPYiQQJt4MwvnL6YuFHoEE5rvj3pitSBA9hEiRtUxMCocxReiiTurt5ccUd?cluster=testnet) at slot 481618416 grew ProgramData from 891,861 to 916,789 bytes, retaining the old ELF with a zero tail.

The [Vault 0 transaction](https://explorer.solana.com/tx/awQpWejKoW5noGz6r2ywyCzk9gTXTPwrWjQ2HCTHmwWvcYn9XVMmAsj8UYiPz4WW2UJA3zTGt8Z7FYGf9913Shd?cluster=testnet) contained only Loader Upgrade. [Proposal 4](https://explorer.solana.com/tx/35cHhh8dsQJjpLQPidfEgHkNnaAqE1b4a6915BvMFaPX4zi2PzizyNkZYzVp6sa37c1ZJ7wghHxak9VmrMMwGx7?cluster=testnet) recorded four distinct approvals ([1](https://explorer.solana.com/tx/5yEhX8Dwzy34rguvRP15FqDhbRVKe68eVdio4p2FTPSW9qyU8uGMqvJKDLFkBw5AciH6HyGGUMVseNK8xazS2ZZx?cluster=testnet), [2](https://explorer.solana.com/tx/3BEZ1Dk8UwA9ZRURmZg7PRJi2FEpqorKEds74NTRPq5Z39XTnXhKMcS87xQWvuPqV5h9cxz1AyLfhdVrmEesFtrR?cluster=testnet), [3](https://explorer.solana.com/tx/Fg1WeGJPuh4HWgMcSoSgiBVjZMaSJHAmQMniodtDKyzTtKac2i4K8ERivy97Mv5zez3VQc2E6zCRdMt4BhptmgP?cluster=testnet), [4](https://explorer.solana.com/tx/ZUkqzseBFiJU2nFMZRHScy6iKW7Hmh2P8XxEPEyqi3imsW9Dp26C48dHjk9gdHjSmFNUQ44h81UdMCGkgoy6w1f?cluster=testnet)). The [execution](https://explorer.solana.com/tx/61v2zLu5Zr2wd7qoEQCvHVXanwfmvuvjQAJYxy3UL6zD8PXufUcPU2HUSCcdBdHmKRXt4hZhTQ4j9Le5PHx2FeYo?cluster=testnet) returned all 2,361,040,675 Buffer lamports to the original payer. Finalized readback at slot 481619236 verified activation, the ELF after the 45-byte header, the unchanged authority, Buffer closure and all 19 protected account observations. The five external pool accounts also matched through activation.

### One functional cycle

| Operation | Finalized slot | CU | Wire bytes | Verified effect |
| --- | ---: | ---: | ---: | --- |
| [Contribute](https://explorer.solana.com/tx/33b2Pns4TK2gN4VdEvwt9kNAYBbhrDVe6Qnr6wcsRJ94tahE88gVG3x3pKN11X1sLu83wpzY1t4MSrotRmZgphtF?cluster=testnet) | 481619293 | 149,982 | 410 | One permanent SOL credited in full to pending custody. |
| [Prepare](https://explorer.solana.com/tx/4KccZAUcF6ZZnCBMHBBEDwWttSeuZEjUCc4xW3iUnLaa4yUJdCqqoUtoHHcB2JxrihXSHJAUQjT19sCgcG72yLM8?cluster=testnet) | 481619368 | 610,403 | 1,094 | 20,920 lamports of eligible yield. Pending liquidity funded 16,839. No withdrawal. |
| [Settle](https://explorer.solana.com/tx/5QQUc5Gk93gkHhiG592mauVeufH7yUruBH7tn5Bjd3wwnDNH66T8B4uWZFPhwwqqiZ51frzmoTYVtvMZBZwJ63Ez?cluster=testnet) | 481619439 | 704,705 | 1,127 | HTFP received 12,341 lamports and Team Owner received 4,079. KIF received 418 before compounding. |
| [Integrate](https://explorer.solana.com/tx/3zuAtM5TT8Akk75XKz662eRSNUPJjAgVoKqvXpjMupvdon17p6e75Ka6RBqfb85PFPtAmt6m5oDhhHUzGkTT4xjh?cluster=testnet) | 481619513 | 603,396 | 863 | Recognized the entire contribution once and returned 1 lamport from escrow. |
| [Place with SP02](https://explorer.solana.com/tx/aEbVWMY2LYWyWkyCoKk54H84Yr4ph5wdS6V69WisFXzSvYcxHxvhJSCVgojHTf1e1TvvwHnQZ5NSmLivYx7NjbY?cluster=testnet) | 481619586 | 957,761 | 921 | Staked 999,983,372 lamports. Minimum and actual issuance were both 745,220,412 raw JitoSOL units. |

The gross split allocated 12,342 lamports to HTFP (59%), 4,079 to permanent compound (19.5%), 4,079 to Team Owner (19.5%) and 418 to KIF (2%). Integer division left two lamports of split dust. The net calculation left one more lamport in escrow until integration. With no active guardians, KIF compounded 209 and carried 209. Prior earned liabilities stayed at 102.

The pre-deposit pool held 4,475,683,546,497 lamports against 3,335,426,200,786 recorded units. The signed cap and actual sponsor debit were both **1 lamport**. The uncorrected full position would have been worth 1,150,005,288. Placement created no eligible yield. At finalized slot 481619605, the vault held 857,021,666 raw JitoSOL units and 1 liquid principal lamport. Cumulative contributions were 1,149,999,999 lamports. Pending, operational surplus and escrow were zero. The five separate 329,600-lamport storage reserves remained intact. The next sequence was 2.

### Actual wallet accounting

The upgrade used 969 transactions with 976 paid signatures. The seeded Buffer saved one signature against the estimate. ProgramData retained 64,189,600 lamports and the Squads accounts retained 3,296,000. Upgrade fees were 4,880,000 lamports and the five functional calls cost another 25,000. RPC rate limits rejected 8 Buffer submissions and 1 later submission during proposal creation. Each original expired without a receipt or fee. The payer balance and affected accounts were verified unchanged before a fresh authorized submission. No paid transaction failed.

[The external payer](https://explorer.solana.com/address/5PBQruUvUg9DrMJ1onM8iM2BXxPcqjRZYmfY9Gbb6DnP?cluster=testnet) funded 3.433431276 Testnet SOL gross and received 2.361040675 back. The net decrease of 1.072390601 includes the permanent SOL, the exact correction, rent increases and network fees. No PIV1 assets paid these costs.

## Local qualification

The base is `f9714d1a2b6bab1106b7b3b14b386d1bc83325b1`, the verified public head at review. The development branch is `codex/piv1-rounding-v3`. The original hybrid worktree, older integration branch and [November installation evidence](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md) remain separate. The newer M4 waiver covers only its historical, unverified scope. M5 remains unready and public D-114 remains suspended.

**Local result.** Both local corrections passed the default and Testnet host profiles, all 14 client tests and all nine candidate Bank tests. The candidate required a 24,928-byte ProgramData extension. The initial Testnet budget was 2.433411275 SOL up front and 0.072370600 SOL after Buffer return, excluding a separately authorized lifecycle. [Original estimate and recovery](#historical-preflight-estimate-and-plan)

## What changes

**A01.** The 25-byte `PIV1SP01` remains strict. The new `PIV1SP02` uses that account prefix including the pool withdrawal PDA, followed by the current guardian registry and an external writable System signer. Both manager/referrer layouts are supported. The sponsor’s top-level instruction binds the source through the selector and fixed accounts, the exact amount, caller minimum and explicit u64 cap. It can also pay the transaction fee. There is no default cap. [Unsigned examples and event decoding](../clients/cli/README.md#local-rounding-and-initialization-candidate)

The program prices the whole position before and after the zero-fee deposit at the authenticated recorded ratios. It checks combined custody against actual mint supply, which may lag recorded supply after burns. With pool totals T and S, historical units Q, queue H and amount A, it computes m = floor(A × S / T), before = H + floor(Q × T / S), raw = H − A + floor((Q + m) × (T + A) / (S + m)), and D = before − raw. Checked products use u128. The fractional loss is less than T/S, so D must be nonnegative and at most ceil(T/S). D must also fit the signed cap. No issuance or no book gain leaves dust for aggregation. The strict empty-pool case stays separate.

Only the System transfer gets sponsor authority. It credits exactly D to principal before the protected pool call and is omitted when D is zero. The pool receives A using only the canonical queue signer and `DepositSolWithSlippage`. The program checks each movement, verifies final account records and commits Config once. Failed transactions leave the earlier committed position intact, subject to external network fees. HWM coverage is required before placement. Final historical value equals opening value, with no change to cumulative contributions, gross yield, carry, KIF or rent. No sponsor credit, right or liability is created.

**A02.** A new Squads-authorized `PIV1IN02` directly allocates Config V2 with five technical reserves and a 1,199-byte Idle distribution V3. V1 and V2 decoders, PDAs and MR02/MR03 rules stay intact. The direct allocation adds 308 bytes over V1. Rent comes from the runtime. On the local genesis schedule the difference is 2,143,680 lamports. At the observed Testnet rates it is 793,100 lamports. The existing V3 vault incurs no such charge.

**PROVISIONAL startup.** `PIV1IB02` recognizes the entire initial pending position once and places its full SOL amount under the same signed limits, all in one instruction. A changed SOL queue requires a new quote. Failed startup leaves the earlier contributions pending and bootstrap available. `PIV1IB01` still supports a positive-book JitoSOL holding, including mixed starts. It cannot consume bootstrap on a SOL-only or zero-book opening. A previously bootstrapped SOL-only vault uses SP02 directly. Later contributions follow ordinary integration. Tiny positive positions can still take a long time to earn a distributable amount. No economic minimum, mandatory seed, new phase or eligibility change was introduced.

## Reproduction

Use the [pinned tools and separate lockfiles](PIV1_INDEPENDENT_REVIEW.md#build-and-reproduce). Use a separate checkout and output for the base. The profile uses only `testnet-bounded-recovery` and `testnet-direct-reserve-prototype`. D-087 is off. The archive is verified in both modes. Candidate mode independently authenticates the replacement ELF and retains the archived PIV1 image for the old initializer and Loader tests. The runner requires the named test, image digest and exactly one passing case per invocation.

```bash
export PIV1_PLATFORM_TOOLS="$HOME/.cache/solana/v1.54/platform-tools"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
mkdir -p out
npm ci --prefix spikes/task-0.4-jito --ignore-scripts
node --test clients/cli/*.test.cjs
cargo +1.97.1 test --locked --workspace --no-fail-fast
cargo +1.97.1 test --locked --workspace --no-default-features \
  --features piv1/testnet-bounded-recovery,piv1/testnet-direct-reserve-prototype --no-fail-fast
bash validation/direct-reserve/build-sbpfv3.sh out/candidate
python3 validation/grant-review/replay-bank.py all
python3 validation/grant-review/replay-bank.py strict
# Historical pre-upgrade observations only
# node validation/grant-review/observe-testnet.cjs
# node validation/grant-review/capture-upgrade.cjs >out/finalized.json
```

The two commented commands performed the original public reads. Both pin the November image and will refuse the upgraded program. The copy case assumes the recorded initialized V2/V3 Idle state, old program, custody, governance and dependencies, a current pool, elapsed cadence and genuine positive yield. Retain the snapshot used for exact replay. A subsequent observation can differ or fail these assumptions. The other Bank cases run offline without that snapshot.

Use the separately recorded candidate digest below. For exact replay, extract `finalized.json` from the local evidence bundle into `out/` in place of a new RPC observation.

```bash
sha256sum out/finalized.json out/candidate/reserve.so
python3 validation/grant-review/replay-bank.py all \
  --candidate out/candidate/reserve.so \
  --sha256 32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d \
  --snapshot out/finalized.json
```

## Verification

The following builds used Rust 1.97.1 on the host, Anza platform-tools v1.54 for sBPFv3, Agave Bank 4.2.0 with `strict-reserve-sbpfv3` and Node 24.19.0. The archive SHA-256 is `f77f6a12dadb1734c35a9106af2199c5b459cd1da04604dd6c3b0c6c5e113033`.

| Check | Base | Candidate |
| --- | --- | --- |
| Default host | **FAILED** 654 passed, 7 failed | **PASS** 658 |
| Testnet host | **PASS** 660 | **PASS** 664 |
| CLI | **PASS** 6 | **PASS** 14 |
| Stripped ELF | 891,816 bytes, identical to November | 916,744 bytes |
| SHA-256 | `aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279` | `32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d` |
| Bank | 4 historical tests, plus strict regression with updated harness | 9 named tests, including the same 4 and strict regression |

The seven original default failures expected enabled recovery. Only those positive tests and a test import now require the recovery feature. Disabled-instruction refusals still run by default. Both trees have existing unused test helper warnings. Solana MCP program checks returned no further fix request. These checks and local code review do not constitute an independent audit.

The initial offline npm install lacked cached packages. Installing the pinned tree without lifecycle scripts and using separate base dependencies resolved setup. The original source check rejected the edited tree as designed. The historical pins remain the default and a separate candidate profile verifies the new sources. The launcher refused a mismatched hash and the archived ELF supplied as a candidate. The first copied-state test assumed immediate release of one lamport of escrow dust. The corrected test checks its presence after settlement and release at integration. Settlement logic stayed unchanged.

### Whole-position receipts

All five cases preserve opening value. Gain and D are in lamports. The two existing-position quotes use H = 1,000,000,000 in the shared vectors. The repeated-placement Bank case starts with additional historical SOL and independent pending funds. The queue at the audit snapshot held only one lamport.

| Local fixture | Q | A | Minted | Gain | D |
| --- | ---: | ---: | ---: | ---: | ---: |
| Testnet slot 481232275 | 0 | 1,000,000,000 | 745,236,760 | 999,999,998 | 2 |
| Mainnet ratio only, slot 486433888 | 0 | 1,000,000,000 | 758,149,352 | 999,999,999 | 1 |
| Testnet | 111,801,254 | 1,000,000,000 | 745,236,760 | 999,999,999 | 1 |
| Testnet | 111,801,254 | 999,999,999 | 745,236,760 | 999,999,999 | 0 |
| Synthetic 3501 / 1000 | 0 | 7 | 1 | 3 | 4 |

For the first placement the 745,236,760 units plus 2 liquid lamports are worth exactly one SOL. The existing-position alternatives produce identical units but require separate signed amounts. Rust and an independent BigInt fractional-loss calculation agree across [26 vectors](../clients/cli/rounding-vectors.csv), including Q = S, partial placements and near-limit inputs. The high-ratio Bank fixture scales T and S equally for stake backing. The small literal values are also tested in the vectors.

Both images refuse strict first placement with 6033 at both observed ratios and succeed at par. Tests cover cap zero, low, exact and high, skipped transfer, alias and signer failures, stale epoch, fee, actual versus recorded supply, carry, minimum, HWM deficit, overflow and repeat placement across host, client and Bank. A deliberately reduced CU budget interrupted the actual stake-pool invocation after a successful sponsor transfer, and again after both pending and sponsor transfers. Bank reconciled every nonzero account byte and lamport, including pool and payer, with only 5,000 lamports of network fee per failed attempt. Successful retries used the intact position. Early third-party IB01, zero issuance, zero token book, partial startup and both replays were refused. Previously deposited dust stayed pending until aggregation.

### Bank execution

The archived program processed SOL contribution and IB01 in the old SOL-only cases. On the candidate both bootstrap selectors rejected replay with 6026. SP02 placed the recognized SOL without new recognition. The [SPL Stake Pool 2.0.3 processor](https://docs.rs/spl-stake-pool/2.0.3/src/spl_stake_pool/processor.rs.html#2561-2729) interface was checked against the pinned adapter and exercised with the archived pool executable. The archived dependencies also matched the public ProgramData digests at capture.

Fresh installation used the real native initializer through Squads with four local approvals from six disposable members. The November path created Config V2 and round V1, then direct preparation failed with 6024. In a separate candidate Bank, permissionless MR02 used 229,680 lamports of designated operating rent for V2 and approved MR03 used 1,914,000 lamports externally for V3. The resulting 16 accounts matched the candidate's direct initialization byte for byte, including balances. No migration ran on a V3 account.

Candidate target rent was 36,922,800 lamports versus 34,779,120 locally. Funding one lamport short failed with 6123. Funding the missing lamport enabled the retry. A second authorized proposal failed at the existing Config with 6000. Direct preparation on the fresh V3 correctly reached the no-yield gate 6043. On Testnet the rent minima at observation were 2,623,925 for V1, 2,708,900 for V2 and 3,417,025 for V3.

| Representative transaction | CU | Message bytes | Wire bytes |
| --- | ---: | ---: | ---: |
| Strict par placement | 940,149 | 261 | 326 |
| Sponsored exact cap | 957,993 | 270 | 335 |
| Sponsored zero correction | 948,788 | 270 | 335 |
| Atomic SOL startup after retry | 980,668 | 270 | 335 |
| Atomic mixed startup | 994,534 | 272 | 337 |
| JitoSOL only | 909,734 | 243 | 308 |
| Squads execution of new initializer | 1,094,107 | 309 | 438 |
| Loader extension | 2,970 | 270 | 335 |
| Squads execution of upgrade | 38,993 | 534 | 663 |
| Copy preparation | 610,403 | 412 | 477 |
| Copy settlement | 704,705 | 414 | 479 |
| Copy integration | 603,396 | 398 | 463 |
| Copy reinvestment | 957,761 | 425 | 490 |

These samples used v0 transactions with lookup tables where applicable. The test ceiling was 1,400,000 CU with a 262,144-byte requested heap and 8 MiB loaded-account budget. The maximums across separate calls were 1,211,774 CU and 1,184 wire bytes. PDA costs vary with disposable identities. Offline SP02 packets without a lookup table took 919 or 952 bytes with one signer and 96 additional bytes for a separate sponsor. All fit 1,232 bytes. No persistent phase or new minimum was needed.

* **Fresh lifecycle.** One local SOL was integrated and staked at par. The second stayed pending. A local transfer of 1,001,000,000 lamports to the external pool reserve followed by SPL pool maintenance increased the actual book value by 1,000,000. The test used controlled local backing and left the PIV1 yield and HWM fields to the program. HTFP received 590,000 and Team Owner 195,000. Of the 20,000 KIF, 10,000 was carried and 10,000 compounded under the existing zero-active rule. Permanent compound was 195,000. After integration of the full second SOL, reinvestment preserved HWM 2,000,205,000 and two SOL of contributions, leaving one liquid lamport and Idle V3.
* **Routing.** Zero shortfall used liquid funding. Positive cases through 1,499,999,999 lamports used the direct Testnet reserve path. Exactly 1,500,000,000 used delayed withdrawal through collection and Idle. Growth above that threshold rejected direct and admitted delayed preparation. The suite also exercised prior DEX receipts and both governed recovery incidents. The 15 bps direct ceiling remains Testnet-only. Gross allocation stays 59% HTFP, 19.5% permanent compound, 19.5% Team Owner and 2% KIF.
* **Initialized copy.** The Bank used the archived Loader v3 ProgramData, a preloaded Vault-controlled Buffer and the observed rent schedule. It executed extension at local slot 1, a real Squads upgrade at slot 2 and activation at slot 3. It retained the same Program and local authority, checked the exact bytes and refund, and compared all 23 copied accounts before lifecycle calls. The simulated multisig used local Vault index 7 and disposable keys. Public Vault 0, index 3 and the public guardians were observed only. That local test exercised no public authority or Buffer upload.
* **Copy lifecycle.** The Bank used the captured Clock epoch and timestamp, pool and balances. A subsequent local one-SOL contribution remained pending through preparation. Observed gross yield of 20,920 funded a target of 16,839 from pending liquidity. Net payouts were 12,341 and 4,079. The 418 KIF split into 209 carry and 209 compound. Prior earned liability stayed 102. One escrow lamport returned at integration. Sequence advanced to 2, contributions to 1,149,999,999 and HWM to 1,150,005,289. Placing 999,983,372 minted 745,220,412 units and cost the signer one lamport plus its separate fee. Final historical custody was 857,021,666 units and one liquid lamport. Eligible yield from the placement was zero and the distribution was Idle.

## Historical preflight estimate and plan

This section preserves the assumptions made before the public run. The verified outcome above takes precedence.

### Verified public opening

Read-only observations used finalized slots 481593090 and 481595707 on 28 December 2026. The latter single-batch account copy has SHA-256 `382674aff9ec9d1e02bb79ea6cb3a781cb40773ae5284412dc9b02f22464219a`. The [existing public record](evidence/piv1-direct-reserve/cycle.public.json) supplies the fixed custody, beneficiary, governance and dependency addresses.

| Role | Confirmed identity or state |
| --- | --- |
| Testnet genesis | `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY` |
| PIV1 | `FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR` |
| ProgramData | `Fr7sxef6YNEbN5k35tV3PCtG6r6CtNRY4MPNFsX2atVZ`, November hash above, deployed at slot 470669821 |
| Config | `CyDLgfDe6boxE41o9PHZy5GnvFiByp45gDbNtNLKWGxr`, V2, unpaused |
| Distribution | `2mdhXtuPErSe9FNwD1fewfTQN5Epsroz9C5nMzTKLnFo`, 1,199 bytes, Idle V3, next sequence 1 |
| Multisig | `2fAMcdsTDRbtoGfqhAM5zf4crQFaQFjWPJ5f23UqmeE5`, six matching members, permissions 7, threshold 4, zero timelock, transaction index 3 |
| Vault 0 and upgrade authority | `7h92e5jpcFZSTqtpyUJzKMfA5jVkG6scaMk7dUKXSsbJ` |
| Stake pool | `Jito4APyf642JPZPx3hGc6WWJ8zPKtRbRs4P815Awbb`, epoch 1127, permissionless, zero SOL deposit fee |
| JitoSOL mint | `J1toso1uCk3RLmjorhTtrVwY9HJ7X8V9yYac6Y7kGCPn`, recorded and actual supply 3,335,426,200,786 against 4,475,683,546,497 lamports |

Historical custody held 111,801,254 units and one liquid lamport worth 150,021,918. HWM was 150,000,998 and cumulative contributions 149,999,999. Pending, prior yield, escrow, operational surplus and KIF carry were zero. Earned liability and economic KIF cash were both 102. Each of five native accounts retained 329,600 lamports separately. The one-lamport queue alone issues zero units.

### Original estimate and approval requirements

Finalized Testnet rent queries at slots 481598070–481598073 and an observed 5,000 lamports per signature give the following estimate. The fee model uses one combined payer and writer for writes, two signatures for Buffer creation, one each for handoff and extension, and two per Squads action. With November's 956-byte payloads there are 959 writes, 969 transactions and 977 signatures in this upgrade estimate. No funding transfers, failed attempts, priority fees or optional governance account closures are assumed.

| Item | Lamports |
| --- | ---: |
| Temporary 916,781-byte Buffer including header | 2,361,040,675 |
| ProgramData increase from 891,861 to 916,789 bytes including header | 64,189,600 |
| Retained Squads transaction and proposal rent, 378 and 646 bytes | 3,296,000 |
| Estimated network fees | 4,885,000 |
| **Up-front budget before refund** | **2,433,411,275** |
| **After verified Buffer return** | **72,370,600** |

Only network fees are expended in this estimate. The other retained amounts fund accounts. Existing ProgramData holds 2,296,871,675 lamports and the new minimum is 2,361,061,275. Growth of 24,928 bytes exceeds the active 10,240-byte minimum. The Bank measured the same rent movements and 75,000 lamports in fees for extension and governance alone. Actual public fees and any separate signer requirements must be quoted on the exact messages. No estimate here is a spending limit.

1. **Approve a new scope.** Obtain explicit founder authority for the exact reviewed candidate, Testnet funding, Buffer, extension, upgrade and separately bounded functional calls. Independently review the commit, lockfiles, reproducible ELF and hashes, current Loader interface, final messages, time window, current balances, finite rents, fees, payer, writer, new Buffer identity and refund address. Verify signer control independently. None is appointed by this plan. Keep all technical funding external to PIV1 custody.
2. **Recheck live state.** Before each dependency, verify genesis, executable bytes, authority, all fixed PDAs and owners, Config, Idle round, reserves, mint, pool freshness, recipients, registry, member permissions, timelock and current transaction index. Recompute the next proposal and transaction PDAs from fresh state. Reconcile any changes. Stop on mismatch or a concurrent operation. Use fresh blockhashes, standard preflight, durable originals and one submission per authorized message.
3. **Stage and extend.** With approved payer, Buffer and writer signatures, initialize one Loader Buffer, write the exact bytes, verify length and digest and transfer its authority to Vault 0. Verify handoff. With the approved funding signer, use the rehearsed native Loader extension of 24,928 bytes. Check the original image with zero padding, unchanged Program and Vault 0, size, balance and slot. Allow activation before a later-slot upgrade. An extension does not itself install the candidate.
4. **Govern and verify.** An authorized member creates the Vault 0 transaction containing only Loader Upgrade with the verified Buffer, Program, ProgramData, Vault and approved refund destination. Create the proposal. Require four distinct current member approvals, then an authorized executor and fee payer. Verify stored bytes, votes and status before execution. At finalized activation compare candidate bytes and hash, Vault 0, Buffer closure and refund, fees, governance rents and all protected accounts. No genesis, IB01, IB02, MR02 or MR03 on this installation.
5. **Validate only under separate functional authority.** Requote from fresh Clock, custody, pending balance, HWM and actual pool. For the path rehearsed here, budget an optional external one-SOL Testnet contribution as permanent principal, five single-signer messages at about 25,000 lamports total, and the separately signed SP02 correction. An additional sponsor signature adds about 5,000. The cap must be selected for that quote. No correction may exceed D. Verify the full pending credit, genuinely eligible yield and cadence, prepare using the actual shortfall, reconcile settlement and KIF, integrate once, then place the recognized queue only when productive. Without the additional contribution the observed shortfall was 16,839 and requires its own direct-route quote. Reassess the route if anything changes. Never force a cycle. Verify events against account deltas, all fees, receipts, Idle status, contributions, HWM, residual queue and unchanged immediately eligible yield from staking.
6. **Stop and recovery.** On uncertainty enter UNKNOWN/HOLD. Reconcile the original signature and actual finalized accounts before any dependent action. No automatic resend, replacement or receipt adoption. A failed stage leaves the prior executable in place until a successful upgrade. Verify any extension and Buffer authority, and obtain scoped authorization for recovery or closure to the approved address. After activation, halt on a mismatch. A return to a compatible verified image requires a separate reviewed Buffer, budget and four-of-six proposal. It cannot reverse economic history or reclaim the extension automatically.

**OPEN.** Mainnet, final acceptance and production cost policy remain outside this qualification. No other audit recommendation was adopted. The pre-guardian production rule and any future minimum remain open. The provisional atomic start fits the tested budget. New contributions can invalidate an opening quote and tiny productive starts can delay eligibility. No unresolved choice required a change to the accepted economics.
