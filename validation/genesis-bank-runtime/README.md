# PIV1 tests in Agave Bank

Run the four release checks locally from the repository root with Rust 1.97.1 and Python 3.

```bash
cargo +1.97.1 fetch --locked --manifest-path validation/genesis-bank-runtime/Cargo.toml
python3 validation/grant-review/replay-bank.py all
```

The [launcher](../grant-review/replay-bank.py) verifies the release ZIP and loads five pinned executables into Agave 4.2.0 Bank. These are the installed PIV1 sBPFv3 image, the Jito stake pool, Stake, Token and Squads. Cargo uses this crate’s lockfile, its vendored Rust compatibility patch and the `strict-reserve-sbpfv3` feature. The launcher runs four named cases from the [production lifecycle target](tests/production_lifecycle.rs).

| Launcher argument | Cases and scope |
| --- | --- |
| `direct` | Reserve withdrawal and settlement, plus settlement of previously frozen DEX receipts |
| `delayed` | Delayed route at the 1.5 SOL shortfall boundary, through collection, settlement and integration |
| `recovery` | Squads approval and execution for both bounded recovery destinations after seeded incidents |
| `all` | All four cases above |

The fixtures provide the account balances, signers and clock locally. The [rent resilience tests](tests/rent_resilience.rs) cover permanent-vault rent floors separately. The [independent review guide](../../docs/PIV1_INDEPENDENT_REVIEW.md) records the measured outcomes, the public Testnet receipts and the remaining qualifications.
