# PIV1
## Perpetual Income Vault 1

**Spend the yield. Leave the principal the fuck alone.**

What if a transaction made today could still be generating revenue fifty years from now? What if a dApp could keep contributing to something long after its last user has logged off?

That's the idea behind a Perpetual Income Vault (PIV).

Commit capital for the long haul, stake it, and distribute the rewards according to predefined rules. Reinvest part of those rewards if you want the vault to grow.

Simple concept. Ridiculously long ambition.

The public Testnet vault has distributed genuine JitoSOL yield and returned to Idle.

[Economic rules](docs/PIV1_MASTER_SPEC.md) · [Architecture](docs/PIV1_TECHNICAL_ARCHITECTURE.md) · [Program source](programs/piv1/src/) · [Build and tests](docs/PIV1_ROUNDING_AND_INITIALIZATION.md#reproduction) · [Testnet receipts](docs/PIV1_ROUNDING_AND_INITIALIZATION.md#one-functional-cycle) · [Open qualifications](docs/PIV1_INDEPENDENT_REVIEW.md#open-for-independent-review-and-production)

## Thinking in decades.

The crypto world measures time in candles, market cycles and whatever shitcoin is trending this week.

We're thinking in decades. Maybe centuries.

A Perpetual Income Vault is designed to preserve its principal indefinitely and generate income for as long as its underlying staking mechanism remains functional. Different blockchains, different staking assets, different beneficiaries. The concept can be adapted to whatever purpose you want it to serve.

**A transaction happens once. Its contribution doesn't have to end there.**

## PIV1: Put SOL behind the attitude.

PIV1 is the first Perpetual Income Vault of the HTFP Project, built on Solana using JitoSOL.

Its primary purpose is to feed the SOL vault backing our community token, [$HTFP](https://github.com/HoldTheFuckingPosition/HTFPtoken).

The plan is to develop games and dApps that send part of their fees to PIV1. The entire contribution becomes additional productive capital, intended to keep generating staking rewards long after the original transaction.

Those eligible staking rewards are allocated as follows:

- **59%** feeds the $HTFP SOL vault, increasing the token's vault price in SOL when received.
- **19.5%** is reinvested into PIV1.
- **19.5%** goes to the Team Owner Pool.
- **2%** is allocated to active guardians under the KIF rules.

These percentages apply to eligible gross rewards, not incoming contributions. Costs and rounding affect net distributions.

New contributions. More productive capital. More potential staking rewards. More capital through compounding.

Year after fucking year.

## We're just getting started.

PIV1 will start small. The games and dApps intended to feed it are still being developed. It will take time for the vault to accumulate meaningful capital.

That's fine. We didn't design this thing for next Tuesday.

We've retained an upgrade mechanism intended to help PIV1 survive major technological changes over its lifetime. Guardians are meant to provide that continuity, not manage ordinary distributions.

The current governance design uses four of six Squads keys, with no mandatory timelock. The authority can upgrade the entire program, and the founder may initially control all six keys. That flexibility comes with governance risk.

**The ambition is perpetual. The technology still has to survive.**

PIV1 is open source. Read it, challenge it, adapt the concept, or build your own version.

## This is a fucking experiment.

Staking rewards can fluctuate. SOL can lose value. Smart contracts, external protocols and governance can fail. Perpetual income is an ambition, not a guarantee.

Under the normal rules, contributions to PIV1 are permanent and create no personal entitlement to its capital or rewards. The program still needs transactions to be submitted; it is not self-executing.

## Read the code. Dig deeper.

[Understand the concept and PIV1](docs/PIV1_OVERVIEW.md) · [Technical architecture](docs/PIV1_TECHNICAL_ARCHITECTURE.md) · [Source code](programs/piv1/) · [Community Guidelines](https://medium.com/@holdthefuckingposition/community-guidelines-e05d90f74c18)

### December 29 release

[Review the shared program and Testnet upgrade](docs/PIV1_RELEASE.md). A small positive funding gap can use direct Jito reserve withdrawal under a 1% maximum cost including rounding. The program still checks available liquidity, principal coverage and timing. Public incident recovery remains suspended.

### December 28 placement and initialization

On December 28, the [Testnet upgrade](https://explorer.solana.com/tx/61v2zLu5Zr2wd7qoEQCvHVXanwfmvuvjQAJYxy3UL6zD8PXufUcPU2HUSCcdBdHmKRXt4hZhTQ4j9Le5PHx2FeYo?cluster=testnet) finalized at slot 481619232. The 916,744-byte program has SHA-256 `32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d`. After one new SOL contribution and a distribution, [sponsored placement](https://explorer.solana.com/tx/aEbVWMY2LYWyWkyCoKk54H84Yr4ph5wdS6V69WisFXzSvYcxHxvhJSCVgojHTf1e1TvvwHnQZ5NSmLivYx7NjbY?cluster=testnet) preserved the full position with a correction of 1 lamport. The vault returned to Idle V3. Fresh initialization was tested locally. [Qualification, hashes and Testnet receipts](docs/PIV1_ROUNDING_AND_INITIALIZATION.md)

### November Testnet record

The November 30 sBPFv3 program was 891,816 bytes. Its SHA-256 is `aa614ccb8b468dd07033892bc36ad8190350b2d1c10e3b7506dcb2cf99110279`. Squads approved the upgrade with four signatures out of six. In the public cycle the JitoSOL reserve credited 4,108 lamports to PIV1 against a 4,113-lamport book debit. Settlement and integration returned the vault to Idle. [Public receipts and accounting](docs/PIV1_DIRECT_RESERVE_TESTNET_RESULT.md)

### Review the current program

- **Reproduce the release** using the [build and test commands](docs/PIV1_RELEASE.md#reproduce). The guide separates public receipts, local Bank executions and outstanding checks.
- **Understand the rules** in the [master specification](docs/PIV1_MASTER_SPEC.md). Ordinary distributions use the configured beneficiaries, six guardians and the on-chain cadence.
- **Inspect the public Testnet vault** through the [current Testnet program](https://explorer.solana.com/address/FxJAXiBCyA6HQhA9T5yhihGJsY4WRAW5XPdsMdhhrDR?cluster=testnet). Run the [December observer and route checks](docs/PIV1_TESTNET_OBSERVER.md) for finalized balances and the next eligible action.

### Build your own vault

A deployment's program ID determines its configuration, custody and distribution PDAs. For an independent instance, choose a fresh program ID, six guardian public keys, a four-of-six Squads multisig and vault, and your two SOL beneficiary addresses. Derive the new PDAs from that program ID. Record the network genesis, the official pool and mint, the recipients and the upgrade authority in your own public manifest. Preserve the protocol checks and permanent-contribution semantics when reviewing a fork.

Start on Testnet with the [initializer manifest template](clients/cli/initializer-plan.example.json). The [historical initializer planner at its verified revision](https://github.com/HoldTheFuckingPosition/PIV1/tree/52366a31bd7d0ca508d5bb4949795f0385babf31/clients/cli) shows how public inputs become unsigned messages. Its source fingerprint is specific to that revision. Follow the [22 November Testnet genesis record](https://github.com/HoldTheFuckingPosition/PIV1/blob/45a39263bcfb3f8bf353cc577bae77a26b4ad93e/docs/PIV1_2026_11_22_ISOLATED_TESTNET_V2.md) for the authority handover, governed initialization and funded genesis, and verify each receipt against your own addresses. The repository's reviewed Testnet fingerprints and source-pinned client fixtures identify the HTFP instance. A fork needs its own qualification. Under the [zlib license](LICENSE), keep the notice in source distributions, mark altered versions and identify the original authorship accurately.

### License

Original PIV1 project code is available under the [zlib License](LICENSE) (SPDX: `Zlib`). Third-party material retains its applicable license and notices.

**Come for the experiment. Stay for the long fucking run.**
