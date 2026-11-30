# Agave Bank validation

This isolated crate pins Agave 4.2.0 and its own Cargo graph. The [genesis test](tests/fresh_rent_v2_genesis.rs) executes the release ELF with genuine Squads and stake-pool program bytes, locally generated signers and historical public inputs. [Reproduce the V2 replay](../../docs/PIV1_RENT_V2_CANDIDATE.md#replay-the-config-v2-genesis)

The [rent test](tests/rent_resilience.rs) exercises changes to the rent floor and checks earned KIF and stored economic balances. From the repository root, after the [V2 build](../../docs/BUILD.md), run the following with a fresh directory for Bank output.

```sh
export PIV1_RENT_ELF="$PWD/target/v2/piv1-rent-v2.so"
export PIV1_RENT_ELF_SHA256=2ea454e9eac013bab063651c6691bf1cf84fad3e5d3e0b67375f2603e4138109
export PIV1_RENT_BANK_DIR="$(mktemp -d)/bank"
RAYON_NUM_THREADS=1 cargo test --locked --manifest-path validation/genesis-bank-runtime/Cargo.toml --test rent_resilience
```

Other targets in [the manifest](Cargo.toml) cover historical initialization, rollback and the multi-stage production lifecycle. Those campaigns have distinct source, artifact, synthetic-account and capture requirements. Their scope and the required inputs are recorded in the [versioned harness manual](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/validation/genesis-bank-runtime/README.md). The vendored procedural macro retains its upstream licenses and recorded hashes.
