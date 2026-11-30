# Where the tests live

| Suite | Scope |
| --- | --- |
| [Math](../crates/piv1-math/) | Checked integer calculations, splits and rounding |
| [Program](../programs/piv1/tests/) | Unit, property, custody, adversarial and instruction tests, with independent fixtures |
| [CLI](../clients/cli/) and [V2 client](../validation/rent-v2-client/) | Offline manifests, source checks, account decoding and unsigned wire format |
| [Agave Bank](../validation/genesis-bank-runtime/) | Local execution of SBF with authenticated program and account inputs |
| [Isolated harnesses](../validation/) | Versioned native and SBF boundary tests, probes and third-party pins |
| [Jito spike](../spikes/task-0.4-jito/) | Earlier stake-pool integration probe with its own manifests and tests |
| [TypeScript scaffold](integration/scaffold.ts) | Input to the root TypeScript check |

[Build commands](../docs/BUILD.md) · [Executed tests, historical evidence and open cases](../docs/QUALIFICATION.md)
