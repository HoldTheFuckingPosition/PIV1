# Direct reserve upgrade and functional trial on Solana Testnet

Finalized execution and accounts are recorded in the [public result](PIV1_DIRECT_RESERVE_TESTNET_RESULT.md).

## Exact candidate and authorization

The founder approved an all-in 15-bps cost ceiling, including Jito withdrawal fees and integer rounding on the exact historical book debit. The approval covers one governed upgrade of isolated strict V2 and one genuinely eligible direct withdrawal through settlement and integration. KW is the existing public funding source `4WKQg3Sm8bvHS8DBmxoiMMi4Fev4mJU6ZLwGSTg6jDna`. The hard operating budget is 2,382,831,075 Testnet lamports. Publication of the tested source and sanitized evidence follows a successful public cycle. M4 is **WAIVED_BY_FOUNDER - NON_BLOCKING - EXACT_SCOPE_UNVERIFIED**. D-114 remains paused.

At finalized slot 470654829, Testnet feature SIMD-0500 was active. The historical sBPFv0 ELF in the local ZIP cannot be installed under this rule. Its five local cycles and receipts remain valid for that artifact. The replacement build uses the same program source, features, integer limits and pinned Anza platform-tools v1.54, targeting sBPFv3. Public feature SIMD-0433 causes the upgradeable loader to resize ProgramData to the exact artifact and refund surplus rent to the specified spill account.

| Binding | Verified value |
| --- | --- |
| Strict V2 base | `c7914950242ac07927eed38a5e1dc3cf2e5f13a8` |
| Direct reserve program source | `a58d4d00fac7142379900a231e94e0824a4130bf` |
| Prior local qualification and founder correction | `c37a2d558dea41e9be2d29335758f75fcd65bf36` |
| New ELF | 891,816 bytes, SHA-256 `aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279` |
| Network genesis | `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY` |
| Existing program and ProgramData | `FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR`, `Fr7sxef6YNEbN5k35tV3PCtG6r6CtNRY4MPNFsX2atVZ` |
| Existing Squads and vault 0 | `2fAMcdsTDRbtoGfqhAM5zf4crQFaQFjWPJ5f23UqmeE5`, `7h92e5jpcFZSTqtpyUJzKMfA5jVkG6scaMk7dUKXSsbJ`, 4 of 6 |
| New Buffer | `7Z71muihDh8gCYZbT1ZLCZAbHg8JD7k3egCaKt7GJkGP`, seed `piv1-rs-aa614ccb8b468dd07033892b` |
| Loader spill / writer | `5PBQruUvUg9DrMJ1onM8iM2BXxPcqjRZYmfY9Gbb6DnP` |
| Governance and functional payer | `GyG1L1eUUpPdawicQdg6cafLBZNGNYLGbWgFud3aEpgb` |
| Index 3 Squads transaction and proposal | `FnRjGBXNq1ShUNncMhwBpbxFiiB6DCwNLFp1uiTviBhJ`, `96n9BLQdb3cMtEvAfzepk3FzZcQJLz1CVUrfC6XfSZz6` |

Use `PIV1_PLATFORM_TOOLS=/path/to/v1.54/platform-tools bash validation/direct-reserve/build-sbpfv3.sh /path/to/output` with the locked Cargo dependencies available. The sBPFv3 Bank fixture activates the v3 runtime capability and SIMD-0500. The two Bank tests exercised 57 transactions. Five complete cycles took 2,048,111 to 2,052,657 CU across three transactions. At a 4,113-lamport debit the Bank recorded 691,275 CU for preparation, 746,615 for settlement and 610,221 for integration. The vault spent 3,066 JitoSOL base units and the recipient escrow received 4,108 lamports. Cost was 5 lamports. The excessive-cost case refused on this ELF.

## Fresh public preflight and spending limits

At finalized slot 470656694 the original V2 was still installed. The initial economic sample gave 5,111 lamports of eligible yield and 4,113 lamports of positive shortfall, with zero pending contributions. All four dependency payloads matched the Bank qualification. Public preflight built the actual seven Squads messages and the three functional packet shapes. The maximum public expense before refund in this reviewed plan is **2,304,912,075 lamports**, 77,919,000 below the founder ceiling.

| Item | Lamports |
| --- | ---: |
| Buffer rent, 891,853 bytes | 2,296,851,075 |
| Squads transaction and proposal rent | 1,302,950 + 1,993,050 |
| 946 originals and 953 native signatures including funding, governance and three functional calls | 4,765,000 |
| KW funding to writer and to fee payer | 2,301,526,075 + 3,381,000 |
| KW funding transaction fee | 5,000 |
| Expected post-upgrade ProgramData rent, 891,861 bytes | 2,296,871,675 |
| Expected refund to writer, including 195,391,000 released from old ProgramData | 2,492,242,075 |

The write phase has 933 disjoint offsets of 956 bytes, with 824 bytes at the final offset. Each write has one durably recorded signed original and one preflight-enabled submission. Within each upload step independent offsets may be in flight together. Verify each individual finalized receipt and the exact cumulative Buffer contents before opening another step. Transfer only the Buffer authority to the existing vault. Store the single Loader Upgrade in Squads, create the proposal, collect four distinct approvals and execute. Verify exact ELF, ProgramData, writer spill, Buffer closure and protected custody. Re-read the economic state, then finalize and reconcile RS01, SD01 and IP01 successively. The activation window is four hours. An unresolved original enters HOLD with recovery by its original signature. The per-step receipts and whole-wallet reconciliations determine actual cost.

[Historical v0 qualification and route rules](PIV1_DIRECT_RESERVE_LOCAL.md) · [Official Jito pool identities](https://www.jito.network/docs/jitosol/jitosol-liquid-staking/security/deployed-programs/) · [Agave feature activation register](https://github.com/anza-xyz/agave/wiki/feature-gate-tracker-schedule) · [SIMD-0433](https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0433-loader-v3-set-program-data-to-elf-length.md)
