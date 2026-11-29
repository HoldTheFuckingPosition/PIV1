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

The isolated Config V2 Testnet deployment and fresh genesis succeeded on 22 November 2026 using official JitoSOL and four-of-six Squads governance. The earlier funded Testnet instance remains on Config V1. Public delayed-withdrawal validation and downstream settlement remain open, as do M4 qualification and genuine D-114 incident recovery (platform-paused). Mainnet admission is a separate release decision.

- [Latest recorded Testnet V2 evidence](docs/PIV1_2026_11_22_ISOLATED_TESTNET_V2.md)
- [Builds and earlier Testnet installation](docs/PIV1_2026_11_19_TESTNET_BUILD.md)
- [Candidate build profile](docs/PIV1_RENT_V2_CANDIDATE.md)
- [Master specification](docs/PIV1_MASTER_SPEC.md) · [Decision register](docs/PIV1_DECISIONS.md) · [Guardian rules](docs/PIV1_MASTER_SPEC.md#11-kif-guardian-system)
- [Program](programs/piv1/README.md) · [CLI](clients/cli/README.md) · [Test plan](docs/PIV1_TEST_PLAN.md)

<details>
<summary>Earlier checkpoints and documentation</summary>

[Previous complete README](https://github.com/HoldTheFuckingPosition/PIV1/blob/0a46df9618e06ac98700061f2c82ea2271c14a65/README.md) · [7 November 2026 checkpoint](https://github.com/HoldTheFuckingPosition/PIV1/tree/58e1d2fbbd8d8ab599bc3f16b553cb36ac7920c0) · [Readiness register](docs/PIV1_M5_TESTNET_READINESS.md) · [Pilot checkpoint](docs/PIV1_PILOT_STATE.md)

Older checkpoints describe their historical scope, not the latest state.

</details>

### License

Original PIV1 project code is available under the [zlib License](LICENSE) (SPDX: `Zlib`). Third-party material retains its applicable license and notices.

**Come for the experiment. Stay for the long fucking run.**
