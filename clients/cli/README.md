# PIV1 Testnet client

The [unsigned encoder](hybrid-instructions.cjs) prepares instructions for the 30 November Testnet program. It checks the source hashes before encoding a public manifest. Its tests exercise the direct-reserve instruction, its account layout, the retired DEX entry path and historical migration compatibility.

From the repository root, install the SDK versions recorded in the [npm lockfile](../../spikes/task-0.4-jito/package-lock.json) and run the six encoder tests.

```bash
npm ci --prefix spikes/task-0.4-jito --ignore-scripts
node --test clients/cli/hybrid-instructions.test.cjs
```

To inspect the public installation, read finalized Testnet accounts with the following command. It takes no signing key.

```bash
node validation/grant-review/observe-testnet.cjs
```

The encoder, observer and their dependencies reuse account decoders, layout definitions, manifest validation and packet budgets from the older CLI, genesis transport and rent-V2 clients. The SDK installation path and these source-pinned modules are retained for reproduction. The [initializer example](initializer-plan.example.json) illustrates the public input fields used at genesis. The [review guide](../../docs/PIV1_INDEPENDENT_REVIEW.md#reproduction-details) records which revisions qualified the earlier standalone planners.
