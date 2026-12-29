# Independent review of PIV1

## Current qualification

Use the [29 December release record](PIV1_RELEASE.md) for the shared program, 100 bp direct ceiling, reproducible builds, test coverage and remaining launch checks. Public D-114 stays suspended. Independent security and economic review is open. M4 remains **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. The founder retired M5 as a gate without running or passing it for this release. Historical status statements below retain their original scope.

## December 28 qualification history

**Verified on Solana Testnet.** Four of six Squads member keys approved the upgrade. Execution finalized at slot 481619232. The vault completed one liquid-funded cycle and returned to Idle V3. The signer covered 1 lamport of rounding on the full position. Placement preserved the book value and high-water mark at 1,150,005,289 lamports. Direct Config V2 and Idle V3 initialization passed in an isolated Agave Bank. The existing vault was never reinitialized. [Reproduce the December candidate and inspect the receipts](PIV1_ROUNDING_AND_INITIALIZATION.md).

Use the [December observer, route matrix and local Bank tests](PIV1_TESTNET_OBSERVER.md) for current checks. The commands and measurements below describe the November release. Use [the November source tree](https://github.com/HoldTheFuckingPosition/PIV1/tree/f9714d1a2b6bab1106b7b3b14b386d1bc83325b1) for the corresponding image. The default Bank runner authenticates the archived ELF. To run a new binary, supply its explicit path and digest as described in the [current release](PIV1_RELEASE.md#reproduce).

## What to verify

PIV1 holds permanent contributions in SOL and JitoSOL. The high-water mark protects recognized principal. Historical asset value above that mark, plus recognized yield carried from an earlier cycle, determines eligible yield. Contributions enter through pending custody and are credited in full at integration. A caller can pay the network fee to advance a round. On-chain accounts determine the amount, destination and route.

The qualification published on 30 November used [source revision e2565e8](https://github.com/HoldTheFuckingPosition/PIV1/tree/e2565e8b1b4cdbcc92ff4974432491c644b83910). The November 30 deployed ELF is 891,816 bytes, SHA-256 `aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279`. Its source and receipts were published at `058195d416e6a1d7c097da79989585ee8174bd22`. A fresh build from that review tree reproduced the November bytes. The November 30 clean build also compared GitHub's complete tree to Git object IDs and reproduced the installed bytes. [Review build and input hashes](evidence/grant-review/build.json) · [Earlier clean build](evidence/piv1-direct-reserve/github-clean-build.public.json) · [Finalized economic receipts](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md)

The November candidate enforces the Testnet trial’s 15-basis-point ceiling on the exact historical book debit. It checks both the quoted pool fee and the integer inequality `(book_debit - native_output) × 10,000 ≤ book_debit × 15`. It verifies actual custody deltas after the stake-pool instruction. The public 5-lamport cost on 4,113 lamports was about 12.16 basis points. External network fees are accounted to the payer. [Reserve accounting code](../programs/piv1/src/integrations/reserve_withdrawal.rs)

## Build and reproduce

Use Rust 1.97.1 for host tests, Anza platform-tools v1.54 for the deployable image, Python 3 and Node.js 24.19.0 for the read-only client. The Bank uses the separate Cargo lockfile for Agave 4.2.0. Run these commands from the repository root. Use an ordinary development machine with sufficient disk for the Agave dependency build. After the one-time dependency fetch, the program build runs offline.

```bash
cargo +1.97.1 fetch --locked
cargo +1.97.1 fetch --locked --manifest-path validation/genesis-bank-runtime/Cargo.toml
export PIV1_PLATFORM_TOOLS=/path/to/anza/v1.54/platform-tools
bash validation/direct-reserve/build-sbpfv3.sh ./out/piv1
sha256sum ./out/piv1/reserve.so
cargo +1.97.1 test --locked --workspace --no-default-features \
  --features piv1/testnet-bounded-recovery,piv1/testnet-direct-reserve-prototype
python3 validation/grant-review/replay-bank.py all
```

The historical Testnet package contains the exact program and the actual Jito Stake Pool, Stake, Token and Squads executables. The Bank launcher checks their digests before loading them. Its seeded balances, guardian signers, timestamps, stake history and address lookup table are local fixtures. The runtime verifies outer signatures and CPI PDA signatures.

## Results by level of evidence

| Scope | What was observed | Evidence |
| --- | --- | --- |
| Public Testnet, November 30 | Real yield of 5,111 lamports. Direct reserve debited 3,066 JitoSOL base units with a book value of 4,113 lamports. PIV1 received 4,108 lamports, paid the beneficiaries, recorded KIF and integrated. The three transactions consumed 1,986,382 CU. | [Finalized signatures, slots, fees and before/after balances](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md) |
| Host, candidate profile | 660 tests passed. The state machine generated 24,576 actions across 192 seeds. It opened 85 direct rounds, settled 41, integrated 40 and rejected two excessive costs with unchanged state. | [Suite results, profile and client versions](evidence/grant-review/regression.json) |
| Local Bank, direct reserve | The two existing reserve tests passed on the installed image, including funded and unavailable reserves, retry, threshold routing and completion of previously opened DEX receipts. | [Bank launcher](../validation/grant-review/replay-bank.py) |
| Local Bank, delayed route | At exactly 1,500,000,000 lamports, direct preparation refused and delayed preparation succeeded. Five successful PIV1 transactions consumed **3,535,004 CU**. The two pool maintenance transactions added 53,258 CU. | [Opening assumptions, per-transaction CU, rents and final ledger](evidence/grant-review/delayed-bank.json) |
| Local Bank, D-114 | Both recovery destinations passed through the actual Squads and PIV1 programs. Six local guardian keys were registered and four different guardians approved each proposal. | [Voters, action hashes, transaction costs and outcome of each branch](evidence/grant-review/recovery-bank.json) |

The delayed Bank started with a synthetic 148 SOL contribution invested in 100 JitoSOL and an opening valuation of 150 SOL. Existing pending SOL of 0.11 covered part of the 1.61 SOL outgoing obligation. The Bank then ran the real stake withdrawal, deactivation, epoch progression, collection, settlement and integration. Collection failed in epoch 1 and succeeded in epoch 2. The program paid 1.18 SOL to HTFP and 0.39 SOL to the team. It credited 0.04 SOL to KIF over a prior 1,234 lamports, compounded 0.39 SOL and recognized the full 0.11 SOL contribution. The closing HWM was 148.50 SOL, cumulative contributions were 148.11 SOL and the vault was Idle. The 2,282,880 lamports of stake rent and 2,721,360 of metadata rent returned to operational custody. The external payer spent 45,000 lamports across nine transactions, including both expected refusals.

For D-114 each opening Bank executed ordinary preparation and first-leg assignment. A separate incident genesis represented the leg already closed with a synthetic **77-lamport cooldown loss** and restored temporary rents. From that point, creation of the Squads transaction and proposal, four approvals, execution by the vault PDA and continuation all ran under signature verification. The resume instruction changed the round receipt and left the economic accounts byte-identical. For **EscrowFunded**, settlement and integration returned the vault to Idle. For **WithdrawalActive**, initiation assigned the remaining 2,950,000,000 JitoSOL units. The second leg's collection and settlement were outside that recovery case. The public recovery procedure remains suspended. The experiment does not establish independent human custody of the six signing keys.

## Reproduction details

The Bank launcher accepts `direct`, `delayed`, `recovery` or `all`. It reads the November 30 archive in the repository, authenticates all five images, and requires each named test to run and pass. After a first pass with retained Agave libraries, the command above rebuilt the Bank in an empty target directory from its Cargo lockfile and passed all four named tests. The measurements come from that fresh build. Test snapshots use ephemeral payer and guardian keys. PDA derivations for new keys can change individual CU readings between runs.

For the model counters and the current unsigned reserve encoder, run:

```bash
cargo +1.97.1 test --locked -p piv1 --no-default-features \
  --features testnet-bounded-recovery,testnet-direct-reserve-prototype \
  --test property_invariants -- --nocapture
npm ci --prefix spikes/task-0.4-jito --ignore-scripts
node --test clients/cli/hybrid-instructions.test.cjs
```

Some earlier offline clients pin exact program source files and, for rent V2, the earlier 967,696-byte ELF. On the pre-cleanup qualification tree, a mixed historical client invocation yielded 35 passes and nine refusals. The initializer, distribution, KIF and withdrawal planners and the rent-V2 inspector check version-specific fingerprints before producing reports. All 49 tests in the three historical client groups passed when run against their own source and required ELF. The six current direct-reserve encoder tests passed on the review tree. The regression record lists the commits and files so reviewers can reproduce those scopes. [Versioned client checks](evidence/grant-review/regression.json)

## Is a public delayed cycle eligible?

At finalized slot **470687433** on November 30, PIV1 was unpaused and Idle after sequence 0. Its 111,801,254 historical JitoSOL units and one historical lamport were worth **150,000,998 lamports**, exactly the protected HWM. Eligible gross yield, pending funds available for distribution, prior-cycle yield and actual shortfall were all **zero**. KW held **383.316914740 Testnet SOL**. The economic balance of the operational rent vault was also zero. The earliest cadence time is **2026-12-10 01:18:51 UTC**. Cadence alone cannot create eligible yield. [Finalized observation and scenario inputs](evidence/grant-review/testnet-observation.json)

With the measured zero pending SOL and carry, the smallest eligible gross yield producing a 1.5 SOL outgoing target is **1,863,354,039 lamports**. It uses separate integer floors on the 59%, 19.5% and 2% outgoing portions. A contribution would increase principal. Funding it as pending liquid SOL may also reduce the shortfall. For an actual delayed withdrawal the on-chain historical JitoSOL budget, current pool valuation, viable validator source and delegation minimum, residual partition, prospective coverage and operational rent must also pass. At this snapshot the pool was updated in epoch 1102, the cluster minimum delegation was 1 SOL and the pool stake-withdrawal fee was 1/1,000. [On-chain admission](../programs/piv1/src/integrations/jito_withdrawal_preparation.rs)

| Assumed simple annual net yield | Days to accrue the target on 200 productive SOL | Productive SOL needed in ten days |
| --- | ---: | ---: |
| 3% | 113.4 | 2,267.1 |
| 5% | 68.0 | 1,360.3 |
| 7% | 48.6 | 971.6 |

These estimates start after capital is integrated and productive. They assume constant yield, no intervening distribution, zero spendable pending SOL and carry, and unchanged rules. No measured Testnet APR is asserted. A small cycle prepared earlier would change the HWM and restart cadence. After a stake split, collection also depends on actual deactivation. The two sampled epoch boundaries were 93,324 seconds apart (25 h 55 min 24 s). The Stake program determines when the specific account becomes withdrawable.

For a hypothetical one-leg 1.5 SOL book debit at the measured ratio, the pool fee and integer conversion imply about **1,500,002 lamports** of cost before cooldown. The estimate excludes any subsequent stake reward or loss. Five single-signer transactions at the quoted 5,000 lamports each would cost **25,000 lamports** before any priority fees. Each additional leg adds initiation and collection. Stake and metadata rent at this snapshot were **844,600 + 1,006,825 = 1,851,425 lamports** per simultaneous leg, advanced by operational custody and returned on normal closure. Setup, contributions or staking transactions would have their own costs. No public funds were committed for this review. The 15-bps direct-reserve limit is approved only for the Testnet trial.

This historical command pins the November installation and will refuse the upgraded image.

```bash
npm ci --prefix spikes/task-0.4-jito --ignore-scripts
node validation/grant-review/observe-testnet.cjs
```

## November review limitations at the time

The public evidence covers the direct-reserve round. A naturally eligible public delayed round, full collection after a partial public recovery, and independently operated guardian custody remain unverified. The present mandate suspends public D-114. M4 retains **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. Its exact scope remains unverified. M5 overall readiness is **NOT READY**. Mainnet economics (including the all-in reserve cost limit), deployment approval and governance custody require separate decisions. An independent security and economic review remains open. [Historical waiver record at the pre-cleanup revision](https://github.com/HoldTheFuckingPosition/PIV1/blob/45a39263bcfb3f8bf353cc577bae77a26b4ad93e/docs/PIV1_M5_TESTNET_READINESS.md)
