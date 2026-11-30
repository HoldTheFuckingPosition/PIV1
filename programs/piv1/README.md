# PIV1 program

PIV1 is a Solana program with a native instruction boundary, Anchor dependencies and a separate pure arithmetic crate. The runtime supplies the program ID. The two recorded Testnet deployments have different addresses. [Program addresses, authorities and ELF digests](../../docs/QUALIFICATION.md)

Start with [the instruction boundary](src/instruction_boundary.rs) for selectors and dispatch, [state](src/state/) for custody and allocation transitions, and [integrations](src/integrations/) for Jito, the stake pool and shortfall routing. The [host tests](tests/) cover the instruction and persistence boundaries, adversarial account inputs and arithmetic properties. The [Bank harness](../../validation/genesis-bank-runtime/) exercises compiled SBF.

[Build and test](../../docs/BUILD.md) · [Architecture](../../docs/PIV1_TECHNICAL_ARCHITECTURE.md) · [Protocol specification](../../docs/PIV1_MASTER_SPEC.md) · [Offline client](../../clients/cli/)
