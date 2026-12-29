# PIV1 Testnet client

The [unsigned encoder](hybrid-instructions.cjs) prepares instructions for the 30 November Testnet program. It checks the source hashes before encoding a public manifest. Its tests exercise the direct-reserve instruction, its account layout, the retired DEX entry path and historical migration compatibility.

From the repository root, install the SDK versions recorded in the [npm lockfile](../../spikes/task-0.4-jito/package-lock.json) and run the six historical encoder tests on the November 30 revision `f9714d1`.

```bash
npm ci --prefix spikes/task-0.4-jito --ignore-scripts
node --test clients/cli/hybrid-instructions.test.cjs
```

To inspect the December 28 installation, use the [watch-only observer](../../docs/PIV1_TESTNET_OBSERVER.md) from the current tree. The November observer remains pinned to its original image.

```bash
node validation/grant-review/observe-current.cjs
```

The encoder, observer and their dependencies reuse account decoders, layout definitions, manifest validation and packet budgets from the older CLI, genesis transport and rent-V2 clients. The SDK installation path and these source-pinned modules are retained for reproduction. The [initializer example](initializer-plan.example.json) illustrates the public input fields used at genesis. The [review guide](../../docs/PIV1_INDEPENDENT_REVIEW.md#reproduction-details) records which revisions qualified the earlier standalone planners.

## Local rounding and initialization candidate

The [placement client](principal-placement.cjs) builds unsigned instructions for the candidate at the isolated Testnet program ID. The November 30 executable does not support the new selectors. The client never connects to an RPC or wallet.

| Selector | Source and effect | Signer |
| --- | --- | --- |
| `PIV1SP01` | Place exactly the requested historical SOL. The 25-byte instruction requires zero loss. | External fee payer |
| `PIV1SP02` | Place historical SOL. Cover the exact rounding difference within a signed cap. | External sponsor and fee payer, optionally the same account |
| `PIV1IB01` | Integrate the initial pending position once when pending JitoSOL already has positive book value. | External fee payer |
| `PIV1IB02` | Integrate the initial pending position and place its full recognized SOL in one instruction. | External sponsor and fee payer, optionally the same account |

Use `quotePlacement(request, state)` with decimal strings for all lamports, token units and epochs. The following example uses the fixed December 27 Testnet ratio and a synthetic opening position. The example cap applies only to this request.

```js
const {quotePlacement} = require('./clients/cli/principal-placement.cjs');
const state = {
  poolTotalLamports: '4475658794555', poolTokenSupply: '3335425462948', mintSupply: '3335425462948',
  historicalSolLamports: '1000000000', historicalJitosolUnits: '0',
  pendingSolLamports: '0', pendingJitosolUnits: '0', hwmLamports: '1000000000',
  currentEpoch: '1', lastUpdateEpoch: '1', lifecycle: 'Idle', paused: false,
  solDepositAuthority: null, solDepositFeeNumerator: '0', configuredSlippageBps: 1,
};
const request = {
  selector: 'PIV1SP02', depositLamports: '1000000000', minimumPoolTokensOut: '745236760',
  maximumSponsorLamports: '2',
};
console.log(quotePlacement(request, state));
```

The example leaves 2 liquid lamports and 745,236,760 JitoSOL units, preserving 1,000,000,000 lamports. For `PIV1SP01` omit the cap. For `PIV1IB01` provide only the selector in the request. The two sponsored selectors encode 33 bytes with the eight-byte selector, version byte 1, deposit, minimum and cap as little-endian u64 values. The sponsor is the last writable signer, immediately after the read-only guardian registry. Submit either sponsored instruction directly. Only the System transfer uses sponsor authority. The sponsor receives no credit or claim.

`planPlacement(input)` takes the request and state above, the program, protocol, transport and resource fields shown in the [unsigned packet tests](principal-placement.test.cjs), and for sponsored calls the sponsor and current protected roles. Use authenticated, reconciled values. Historical SOL excludes rent, pending funds and prior-cycle yield. Keep the payer's fee budget separate. A quote only checks supplied observations. The program independently enforces the current pool, custody, role, signer and rent constraints. If the required correction exceeds the cap, the plan reports it and returns no packet. For dust with zero issuance or zero book gain, wait for a larger eligible amount. Compare other amounts using separate quotes. The client never adjusts a signed amount. `decodePlacementEvent(bytes)` decodes Anchor payloads. Validate the emitting program, transaction success and account changes separately.

For a **fresh local installation**, use [planFreshGenesis](fresh-genesis.cjs) with the complete initializer declaration and runtime rent minima in decimal lamports keyed by account size in bytes (0, 84, 165, 210, 1014 and 1199). It reports gross rent for the 16 unfunded PIV targets. Include payer reserves, Squads, ALT and fees separately. `decodeFreshRound(programId, bytes)` checks the canonical V3 Idle header and empty body. Existing Testnet accounts require neither genesis nor bootstrap.

```bash
node --test clients/cli/principal-placement.test.cjs clients/cli/fresh-genesis.test.cjs
```

The historical source checks above belong to their original revisions. Run the November 30 encoder suite on the unmodified `f9714d1` tree.
