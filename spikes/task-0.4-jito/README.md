# Jito stake-pool probe

This separate workspace records the early investigation of direct SOL deposits, stake withdrawal and native settlement through a Jito-compatible stake pool. Its historical program ID and test receipts belong to the probe. The PIV1 V2 client still consumes the web3.js package installed from this directory's pinned npm lock.

For local client validation, use the Node and npm versions in the [root manifest](../../package.json).

```sh
npm ci --ignore-scripts
npm run check
npm run test:client
```

Run these commands from this directory. The other scripts include operations against a configured Solana cluster and require their original fixture and authority context. [Historical procedures](https://github.com/HoldTheFuckingPosition/PIV1/blob/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/spikes/task-0.4-jito/README.md) · [Public probe evidence](https://github.com/HoldTheFuckingPosition/PIV1/tree/70ef6ee166efdba937b256ebc4e86a01a5ddb9b7/docs/research)
