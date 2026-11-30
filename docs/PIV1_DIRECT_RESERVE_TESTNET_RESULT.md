# PIV1 direct reserve withdrawal on Solana Testnet

The installed sBPFv3 image completed preparation, permissionless settlement and integration on Testnet. Its 891,816 bytes have SHA-256 `aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279`. The finalized Squads execution at slot 470669821 installed the candidate and the instance returned to Idle at the end of sequence 0. [Upgrade receipt](https://explorer.solana.com/tx/55NqLihyowgUpYL1LhUFfpkxsRrDmXx2tHzqkvokfHa5yRqw77RaQGYMnwqpdfhH2zY3UVKJRVFmj8ds3Dcw3c7w?cluster=testnet)

## Public identity and custody

Genesis `4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY`, PIV1 `FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR`, ProgramData `Fr7sxef6YNEbN5k35tV3PCtG6r6CtNRY4MPNFsX2atVZ`. The Executed Squads proposal records four distinct approvals from six members and transaction index 3. Its vault is `7h92e5jpcFZSTqtpyUJzKMfA5jVkG6scaMk7dUKXSsbJ`. The upgrade retained owner, executable flag, balance and data digest for 19 protected accounts. The companion JSON includes public addresses and the account digests.

## Functional result

| Transaction | Finalized slot | CU | Network fee in lamports | Explorer |
| --- | ---: | ---: | ---: | --- |
| prepare | 470669864 | 664,642 | 5,000 | [receipt](https://explorer.solana.com/tx/5286gUW1FEN6JYEpu2HsTNRB9HR5juxWsmAv6AqqhVgU2u1bBYXmHd6rfNqcyT5BF7cQoyeVL5WSt98hg5mEmmYX?cluster=testnet) |
| settle | 470669894 | 713,556 | 5,000 | [receipt](https://explorer.solana.com/tx/3cPcbBFVjSEjfeh7A2thZVHopE7bdFqmencqjGnJzK7mViRyeZmJtY8VqQgk54rxUxtdeF9EgMcY1mzVV1TcT7WQ?cluster=testnet) |
| integrate | 470669925 | 608,184 | 5,000 | [receipt](https://explorer.solana.com/tx/A7hZAdL4jvo1RNjDDThan5o288bkv4SG3vSp7LHniYVa6K7B6DcgfcyL9ADNiLqw7C2A7ChqWVhy68fDdZcAhDK?cluster=testnet) |

The functional path used **1,986,382 CU**. The runtime logged the stake-pool instruction `WithdrawSolWithSlippage`. The principal JitoSOL vault spent 3,066 base units. The manager received 4 base units and 3,062 were burned. At the frozen ratio the position debit was 4,113 lamports. The reserve credited **4,108 lamports** for the 4,113-lamport shortfall. The combined fee and rounding cost was **5 lamports**. The experimental Testnet limit was 15 bps. Public network fees appear separately.

| Accounting item | Lamports |
| --- | ---: |
| Gross yield | 5,111 |
| Permanent compound | 996 |
| HTFP paid | 3,010 |
| Team/owner paid | 995 |
| KIF allocation | 102 |
| Additional claimable KIF liability | 102 |
| Full contribution integrated | 0 |
| Protected HWM before / after | 149,999,999 / 150,000,998 |
| Cumulative contributions before / after | 149,999,999 / 149,999,999 |

## Fees and rent

Operational funding transferred 2,301,526,075 lamports to the Buffer writer and 3,381,000 lamports to the governance and functional fee payer. The campaign used 946 finalized transactions, 953 signatures and 4,765,000 lamports in network fees. Its 933 writes used 956-byte chunks with a shorter final chunk. The temporary Buffer held 2,296,851,075 lamports and closed on upgrade. ProgramData rent went from 2,492,262,675 to 2,296,871,675. The writer received 2,492,242,075 lamports, including the Buffer return and 195,391,000 lamports released from ProgramData. The two retained governance accounts hold 3,296,000 lamports. Up-front rent plus fees totaled 2,304,912,075 against an approved maximum of 2,382,831,075.

## Evidence scope

[All finalized receipts](evidence/piv1-direct-reserve/transactions.tsv) lists every public signature, CU count, fee and payload hash. [Decoded accounting and governance](evidence/piv1-direct-reserve/cycle.public.json) includes four observed lifecycle snapshots, official Testnet pool and mint addresses, fees and reserve balances. Snapshot names identify the next call. The prepare snapshot precedes withdrawal, settle follows preparation, integrate follows settlement and complete follows integration. Transaction balance changes identify the movement attributable to each action.

The sBPFv3 Bank fixture produced the following end-to-end samples under the prototype cap. Its exchange ratio and fee can differ from the public pool.

| Local shortfall in lamports | Historical debit | SOL received in lamports | Total cost in lamports | Complete CU |
| ---: | ---: | ---: | ---: | ---: |
| 1,000,000 | 1,000,000 | 999,200 | 800 | 2,052,543 |
| 4,113 | 4,113 | 4,108 | 5 | 2,048,111 |
| 1,499,999,999 | 1,499,999,999 | 1,498,799,999 | 1,200,000 | 2,052,609 |
| 50,000,000 | 50,000,000 | 49,960,000 | 40,000 | 2,052,530 |
| 40,000,000 | 40,000,000 | 39,968,000 | 32,000 | 2,052,657 |

Boundary, retry, stale-pool, excessive-fee, intervening-contribution and replay scenarios were exercised on an isolated Agave Bank. Public evidence covers the funded route and the exact cycle described here. Mainnet operation and final economic policy require separate decisions. Reproduce the local profiles using the source and instructions supplied with the archive.
