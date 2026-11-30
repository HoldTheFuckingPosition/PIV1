# Inspect PIV1 and prepare unsigned instructions

The release-matched Config V2 client lives in [validation/rent-v2-client](../../validation/rent-v2-client/). It checks the program source, stripped ELF, client fixtures and web3.js dependency before processing an input. The native instruction selectors and ordered accounts are the program interface. This tree has no generated Anchor IDL. [Instruction dispatch](../../programs/piv1/src/instruction_boundary.rs)

## Inspect a snapshot from a clean checkout

From the repository root, follow the [V2 build](../../docs/BUILD.md), use Node 24.19.0 and install the locked client dependency. The small example below first checks the V2 bindings, then decodes a retained public snapshot of the earlier Config V1 instance.

```sh
npm ci --ignore-scripts --prefix spikes/task-0.4-jito
export PIV1_V2_ELF="$PWD/target/v2/piv1-rent-v2.so"
node validation/rent-v2-client/rent-v2-client.cjs --verify
node validation/rent-v2-client/rent-v2-client.cjs --inspect \
    validation/rent-v2-client/fixtures/testnet-v1.json
```

The second command reports Config version 1 for the supplied fixture. The release client also accepts public JSON declarations for `--genesis`, `--mr02`, `--mr03` and `--jito-pair`. The last constructs the unsigned contribution and bootstrap instructions for official JitoSOL. The [client tests](../../validation/rent-v2-client/rent-v2-client.test.cjs) supply the expected JSON shapes, account order, signer roles and rejected inputs. These commands run offline and require no wallet.

## Versioned planners

This directory retains clients, examples and tests for individual instruction families, including intake, principal staking, distribution, delayed withdrawals, KIF, pause, recipient updates and guardian synchronization. Their source checks bind to particular historical versions. A source-binding refusal protects callers who select a mismatched version. Use the V2 commands above for the published V2 profile. [Version-specific client manual](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/clients/cli/README.md)

The historical initializer tests use only the public keys, ALT data and governance fields in [their fixture](fixtures/historical-initializer.json). These fields reproduce the original D-047 inputs from the [ALT record](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_TESTNET_FUNDING_ALT_SETUP.json), [package](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_TESTNET_PACKAGE_DRAFT.json) and [identity inventory](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/PIV1_TESTNET_IDENTITY_SETUP.json).
