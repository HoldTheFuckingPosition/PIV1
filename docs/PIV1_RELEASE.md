# PIV1 release rehearsal · 29 December 2026

[Program source](https://github.com/HoldTheFuckingPosition/PIV1/commit/cad388419d63b802c6160cabcde89b26f75c0737) · [Watch once](PIV1_TESTNET_OBSERVER.md) · [Protocol](PIV1_MASTER_SPEC.md) · [Testnet identities](PIV1_TECHNICAL_ARCHITECTURE.md)

The Testnet and offline production builds use the same Rust entrypoint, locked dependencies and default features. Both clean builds produced **916,744 bytes** with SHA-256 `927668926b0fd11443d3b48f784eeb3d4910f04fec5cd2252e62e241a8b2f97b`. Only public instance bindings differ. The former direct and recovery flags are gone. The historical principal-rounding experiment cannot be compiled into a deployable image.

## Testnet execution

**Finalized at slot 482038499.** The [Loader upgrade](https://explorer.solana.com/tx/5cmxAnPZedrmt8WgAmXRZbC16a3EsMtFZ6cKBePdcfYxu65irVzWxgRTwxNYJEuzrKTXfa2p9hPfzCUUYic7dK4o?cluster=testnet) replaced the [28 December image](PIV1_ROUNDING_AND_INITIALIZATION.md) in place. The read at slot 482038508 confirmed the ELF after the 45-byte ProgramData header, unchanged capacity and Vault 0 authority, and closure of this Buffer. The 20 protected address observations matched, including the two unallocated authority addresses. No extension, migration, reinitialization, beneficiary change, permanent deposit or public recovery occurred.

| Stage | Public receipts |
| --- | --- |
| [Buffer creation](https://explorer.solana.com/tx/2pXVeszpkbL4ffK9J11yy9gjsN1oUS2fzc39z2qmh5BrLgW6T1EZaiuJ6zgyZyUVmpc7HrMZt94FPDKkoQwV37Ch?cluster=testnet) | 908 writes from [first](https://explorer.solana.com/tx/5k9tt2raty6M2xUj46TBvqZ9c5hXixUk7dRGTRkqgrn3gfesqhPg4zXPQwmDhBvvgjmTHu6eMj7YGEWvbDcn9rdL?cluster=testnet) to [last](https://explorer.solana.com/tx/2fakLs8jmJmnRsnZvfejQvZNAFuEJHV3KcKcgDeTmYAq5FDfap2EwJTodptRubzK9BqeH8ZckBCCmBxm3zm8Tg2L?cluster=testnet). All bytes matched at slot 482038173 before [handoff](https://explorer.solana.com/tx/2MwivYujTETgLUZER3ZUtXDPFEJ6rs8XeNSgMGLQ2fsAoaBuEw971NFFBi4Ncdc2rWHhCEyfHhkiQHa3ec2DXAGK?cluster=testnet). |
| [Vault transaction 5](https://explorer.solana.com/tx/5ETgCejg1ZLYUTFLPrD3UMqW37wZYPXz23vMwGw3xjjpFYRE7pj15V6FrVcpzcLJibA984J82AZRWVKU7nSB6cbS?cluster=testnet) | One upgrade action. [Proposal 5](https://explorer.solana.com/tx/2sLYVMkz7MTSTo1mbsqupHcFKgC6UyJTUTPCrwDLhyBakb2Xn5UuArwUona56ofr9khvQ15M4MQiqLKj6vLqRDqY?cluster=testnet) received four approvals ([1](https://explorer.solana.com/tx/5FtmjPUExEbyn1VYXNvtJsvTGh7eEtfXA2w5g6eaUTyXeXkCYdC2r5BMd81jEpGFdMFcPsmdVjJj8uRZhviFotc6?cluster=testnet), [2](https://explorer.solana.com/tx/447xYkvyQdVummtu1fX5G6HffMAXBjtru7p7hFvMfyfWxiWPixgecL45jNMk8nPz2EKKB6Go79MRnYRrncZEWZ5B?cluster=testnet), [3](https://explorer.solana.com/tx/2rRUCbA9HMQ1h7pgXyYRFsRXivTtCnWmK13TykVCop6sLbnKZkpkd7jonYxbiyDTG9S7GYwHFRpucXddK1NfsqJZ?cluster=testnet), [4](https://explorer.solana.com/tx/2RuEuRYJDvpXuADn4RL64pFgTh5BmDwiGpqKwjEC1EZZ2arw8s157thf4QGYXEuiXNbCDLx9PKcJJbXHQqoZvuUL?cluster=testnet)) under the six-key threshold with zero timelock. |
| Accounting | 917 finalized transactions, 924 paid signatures, no paid failures. Fifteen rate-limited originals expired without receipts or fees. Each replacement followed an expiry and state check. |

The [external payer](https://explorer.solana.com/address/4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna?cluster=testnet) started with 383,316,914,740 lamports. Gross debits were 2,368,956,675. All 2,361,040,675 temporary lamports returned to the payer. Fees of 4,620,000 and retained Squads rents of 1,302,950 and 1,993,050 account for the entire net debit of **7,916,000 lamports**. The closing balance was 383,308,998,740.

**Observed at finalized slot 482038764.** Config V2, unpaused Idle V3, next sequence 2. Contributions remained 1,149,999,999 lamports and HWM remained 1,150,005,289. Historical assets were 857,021,666 raw JitoSOL units plus 1 lamport, worth 1,150,011,248 lamports at that observation. Pending, prior yield, escrow and operational surplus were zero. KIF held 102 owed plus 209 carried. Each SOL vault retained 329,600 technical lamports.

**Unsigned simulation only.** At slot 482038769, RS01 returned 6038 after 122,303 CU. The ten-day clock runs from 2026-12-28 01:50:43 UTC. The snapshot projected a 4,796 debit and 4,790 native output, with 1 lamport of rounding in the 6-lamport cost. No new public cycle ran. Recheck at **2027-01-07 01:50:43 UTC** using `node validation/grant-review/observe-current.cjs`. Revalidate every gate against fresh data.

## What changed

Both preparation guards now select the same route with default features. Only new direct withdrawals have the inclusive 100 bp fee and total-cost ceilings. The [exact debit and net distribution rules](PIV1_MASTER_SPEC.md#liquidity-and-cadence) preserve principal, HWM, pending recognition, 59% / 19.5% / 19.5% / 2%, and the separate one-basis-point constraints. Historical direct and DEX receipts retain their own settlement terms. No discretionary fallback exists.

The compiled program includes bounded incident collection, four-vote recovery and the existing migrations. Recovery authenticates the incident, generation, snapshot and destination. It preserves loss, protected obligations and coverage. **Public D-114 remains suspended.** The founder may control all six keys initially. Four signatures establish distinct approving keys only.

## Local qualification

| Evidence | Observed result |
| --- | --- |
| Clients and observer | 23 offline client and cost tests, 3 release binding tests and 4 observer checks passed, including a finalized Testnet read. |
| Focused host tests | 155 passed across the library and eight integration suites. Includes fee encodings, limits, lifecycle, guardian periods, coverage and rollback. |
| Compiled release in Agave 4.2.0 | 13 cases across ten suites, including the in-place rehearsal. Entry and phase checks ran against the ELF. Local signers and incident inputs were disposable. |
| Routing | PD01 at zero. RS01 rejected gaps 1, 2 and 100. At 199 / 200 / 210 lamports the measured or quoted costs were 2 / 2 / 3. Only 200 passed. A 1,000 debit costing 2 passed. Reserve depletion blocked 16,839 until replenished. RS01 settled 1,499,999,999. PW01 started at 1,500,000,000 and 1,500,000,001. The equality case reached Idle. |
| Clocks and KIF | Verified ten-day cadence and the special technical 24-hour retry. Two periods with no active guardians compounded half the combined net KIF and carry each time. Three later active keys each earned 3,523,333, leaving 1 carried and preserving 1,234 already owed. A heartbeat is optional. |
| Recovery | Both incidents seeded a closed first leg with a 77-lamport loss. Real local Squads execution with four approvals resumed EscrowFunded or WithdrawalActive. The partial incident completed the remaining leg after cooldown. Both restored rent, settled and integrated once. Invalid collection, snapshot, governance and replay attempts were refused. |
| Isolated upgrade | A finalized Testnet copy at slot 482021002 retained the previous ELF, initialized state, multisig address and Vault 0. Local governance used replacement signing keys. The Loader upgrade preserved 23 checked accounts. After the cadence refusal, moving only the local Clock enabled a direct cycle through Idle. Book value and HWM both ended at 1,150,006,617 lamports. |
| Local payments | The Agave fresh-start payment credited 12,341 spendable lamports over rent. A separate local VM paired historical PIV1 and HTFP V2 accounts with a synthetic receiver and shifted Clock. It delivered 4,790 on a 4,796 debit, credited 3,510 to the reserve and exercised Redeem for 1,000,094 lamports. No cross-network transaction occurred. |

## Reproduce

Use Node.js 24.19.0, Rust 1.97.1, the separate locked Bank workspace and Anza [platform-tools v1.54](https://github.com/anza-xyz/platform-tools/releases/tag/v1.54) for x86-64 Linux. The build checks toolchain revision metadata, target feature fingerprint and the stripped image hash. Use new output directories. Fetch the locked dependencies once if uncached.

```bash
cargo +1.97.1 fetch --locked
cargo +1.97.1 fetch --locked --manifest-path validation/genesis-bank-runtime/Cargo.toml
npm ci --prefix spikes/task-0.4-jito --ignore-scripts
export PIV1_PLATFORM_TOOLS="$HOME/.cache/solana/v1.54/platform-tools"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
build=validation/direct-reserve/build-sbpfv3.sh
bash "$build" testnet out/testnet
bash "$build" production-offline out/offline
cmp out/testnet/reserve.so out/offline/reserve.so
elf=out/testnet/reserve.so
hash=927668926b0fd11443d3b48f784eeb3d4910f04fec5cd2252e62e241a8b2f97b
node validation/direct-reserve/check-release.cjs testnet "$elf"
node --test clients/cli/*.test.cjs validation/direct-reserve/check-release.test.cjs validation/grant-review/route-cost.test.cjs
cargo +1.97.1 test --locked --offline --jobs 1 -p piv1 --lib --test property_invariants \
  --test recovery_execution --test withdrawal_preparation_execution --test legal_lifecycle \
  --test guardian_operations --test settlement_execution --test principal_deposit_execution \
  --test distribution_preparation_execution --no-fail-fast
runner=validation/grant-review/replay-bank.py
for suite in routes direct recovery delayed periods payment strict rounding genesis
do
  python3 "$runner" "$suite" --candidate "$elf" --sha256 "$hash" || exit 1
done
# This check reads public Testnet.
node --test validation/grant-review/check-current.cjs
```

The separate upgrade replay needs the preserved pre-upgrade `december-copy.json`, SHA-256 `ce27a2c3dad53803f4da5d76d077296840de1169781cd1c2da8d6f7b0488a529`. Run `python3 "$runner" upgrade --candidate "$elf" --sha256 "$hash" --snapshot december-copy.json`. The [capture tool](../validation/grant-review/capture-december.cjs) requires proposal 4 and its predecessor image. A fresh read after the upgrade cannot reproduce those inputs. The paired HTFP redemption also uses separate offline evidence. The public Bank payment suite exercises only the PIV1 side.

## Launch checklist

1. **Network inputs remain open.** Export `node validation/direct-reserve/check-release.cjs --template production-offline > launch.json`. Supply independently verified public identities and image hashes on the intended network. Check genesis, Loader ownership, executable versions, actual pool links, epochs, layouts, fees, stake and rent requirements. Authenticate payer, recipients, all six members in byte order, permissions, current four-vote threshold, zero timelock, Vault 0, proposal history and absence of conflicting authorities.
2. **Check the bindings offline.** Run `node validation/direct-reserve/check-release.cjs production-offline out/offline/reserve.so launch.json`. The intended HTFP reserve is `33S4fefxDJ9Bz6KmHns37uvwcWSPQnsEyopAZ6YtJpdo`, derived from `CseQKCWvi4EA2o3oa11Age4p4xKWSLuzjWCzitASrPJu` and `sol-vault`. Testnet retains `5pukxBoNYTAv5rJTJqNtbjihCWrYwk5ZCCY6Cz7hse8H`. A static match cannot authenticate wallets, deployed dependencies or launch readiness.
3. **Choose and rehearse startup.** Governed IN02 initializes Config V2 (1,014 bytes) and Idle V3 (1,199 bytes) directly. IB01 accepts initial JitoSOL with positive book value. SP02 supports a signed, capped correction on recognized queued SOL. SOL-only atomic IB02 passed local fresh-start and retry cases and remains provisional. Select the launch route and test actual funding, rent, packet sizes, sponsor bounds and receiver readiness. There is no new minimum contribution.
4. **Remaining work.** Verified launch identities and a rebuild suffice for the program if the fixed Jito, Token, Stake and Squads identities, layouts and behavior match. Different fixed dependencies would require review and potentially code changes. Qualify deployment and operational clients separately for the intended network. The supplied transaction clients remain Testnet-specific. Obtain independent security and economic review and separate launch approval.

M4 remains **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. M5 was retired by the founder for this release. No M5 campaign ran or passed. Production access, deployment, independent wallet custody and a naturally eligible public round on the new image remain outside the local evidence.
