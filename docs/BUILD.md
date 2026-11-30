# Build and test the published Config V2 profile

Use Linux x86-64 for the byte comparison below. The repository pins host Rust 1.97.1, Anchor 0.32.1, Node 24.19.0 and npm 11.17.0. Host Rust runs the tests. Solana platform-tools v1.54 provides the separate SBF compiler and linker. Allow space for both dependency graphs, especially the optional Agave Bank graph.

## Reproduce the Testnet ELF

Start in the repository root with the pinned host Rust toolchain available. Download the Linux x86-64 platform-tools archive and verify its SHA-256 before extracting it. Set `PIV1_PLATFORM_TOOLS` to the extracted directory containing `rust/` and `llvm/`. [Platform-tools v1.54 release](https://github.com/anza-xyz/platform-tools/releases/tag/v1.54)

```sh
echo 'fcc41631c7f77561bf5412218bf297501dccf0305ea280f338f0ace2aab9f31e  platform-tools-linux-x86_64.tar.bz2' | sha256sum -c -
cargo fetch --locked
export PIV1_PLATFORM_TOOLS=/absolute/path/to/platform-tools
export PIV1_TARGET_DIR="$PWD/target/v2"
sh tools/build-v2.sh
```

The script verifies the 80 production source hashes, builds with the locked graph, enables only `testnet-bounded-recovery`, strips the ELF and checks the deployed digest. The expected output is 967,696 bytes with SHA-256 `2ea454e9eac013bab063651c6691bf1cf84fad3e5d3e0b67375f2603e4138109`. The default feature set and the earlier relaxed initial rounding feature produce different profiles. [Release evidence and feature provenance](PIV1_RENT_V2_CANDIDATE.md)

## Host, client and runtime tests

```sh
cargo test --workspace --locked --no-fail-fast --tests --features piv1/testnet-bounded-recovery
npm ci --ignore-scripts
npm ci --prefix spikes/task-0.4-jito --ignore-scripts
npm run check
export PIV1_V2_ELF="$PIV1_TARGET_DIR/piv1-rent-v2.so"
node --test validation/rent-v2-client/rent-v2-client.test.cjs
node --test --test-concurrency=1 clients/cli/*.test.cjs
```

The Cargo workspace includes math, state-machine, property, custody and adversarial instruction tests. The Node glob also exercises earlier planners with historical source pins. Some refuse newer source. The standalone V2 client checks its exact source, fixture, SDK and ELF bindings. [Results and known failures](QUALIFICATION.md)

For an execution of the compiled SBF in Agave Bank 4.2.0, follow the [genesis replay instructions](PIV1_RENT_V2_CANDIDATE.md). The harness uses captured public account bytes, a local ledger and locally generated test actors. Public Testnet receipts document a separate execution. Older harnesses and their lockfiles remain under [validation](../validation/). Their version-specific scripts, pins and inputs are indexed in [qualification history](QUALIFICATION.md#historical-evidence).
