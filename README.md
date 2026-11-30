# PIV1
## Perpetual Income Vault 1

**Spend the yield. Leave the principal the fuck alone.**

What if a transaction made today could still be generating revenue fifty years from now? What if a dApp could keep contributing to something long after its last user has logged off?

That's the idea behind a Perpetual Income Vault (PIV).

Commit capital for the long haul, stake it, and distribute the rewards according to predefined rules. Reinvest part of those rewards if you want the vault to grow.

Simple concept. Ridiculously long ambition.

*PIV1 is currently being tested on Solana Testnet. Mainnet qualification remains open.*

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

### Development and verification

| If you want to… | Start here |
| --- | --- |
| Understand the economics and governance powers | [Protocol specification](docs/PIV1_MASTER_SPEC.md) |
| Build the deployed V2 binary or run the tests | [Build and test](docs/BUILD.md) |
| Inspect account data and construct an unsigned request | [Client guide](clients/cli/README.md) |
| Check program addresses, deployment receipts and open qualifications | [Evidence and limitations](docs/QUALIFICATION.md) |

### License

Original PIV1 project code is available under the [zlib License](LICENSE) (SPDX: `Zlib`). Third-party material retains its applicable license and notices.

**Come for the experiment. Stay for the long fucking run.**
