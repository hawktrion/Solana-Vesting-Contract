# Solana Vesting Contract

An Anchor/Solana program for managing a fixed 18-month token vesting allocation and a separate 72-month liquidity-token release schedule.

The program uses Token-2022, stores configuration in a PDA, and keeps treasury funds in two PDA-controlled token accounts.

## Features

- Owner-controlled initialization and vesting start
- 18-month, 30-day-per-month vesting schedule for whitelisted wallets
- One vesting claim per UTC day per wallet
- 72-month liquidity release schedule with a 12-month cliff
- Separate vesting and liquidity treasuries
- Configurable liquidity withdrawal authority
- On-chain allocation and treasury-solvency checks
- Token-2022 checked transfers

## Fixed Configuration

These values are configured in `programs/hello-anchor/src/lib.rs`:

| Setting | Raw token amount |
|---|---:|
| Total vesting allocation | `33,938,669,000,000` |
| Liquidity allocation | `23,090,836,000,000` |

Amounts include token decimals. The raw values must therefore be converted according to the configured mint decimals.

The 18-month vesting schedule is:

| Months | Release |
|---|---:|
| 1 | 10% |
| 2-6 | 8% each month |
| 7-11 | 6% each month |
| 12 | 4% |
| 13-15 | 3% each month |
| 16 | 3% |
| 17-18 | 2% each month |

The liquidity schedule has 12 months at 0%, followed by monthly releases ranging from 0.7% to 2.2%, with the remainder finalized in month 72.

The whitelist and individual allocations are also compiled into `AIRDROP_WHITELIST` in the Rust source.

## Program Accounts

The main PDA seeds are:

| Account | Seed |
|---|---|
| Config | `sosana-vesting` |
| Vesting treasury | `vesting`, config PDA, mint |
| Liquidity treasury | `sosana-liquidity`, config PDA, mint |
| User vesting state | `white-list`, user public key |

## Instructions

| Instruction | Description |
|---|---|
| `initialize` | Creates configuration and the vesting/liquidity treasuries for a mint |
| `vestingStart` | Owner starts vesting at a normalized future timestamp |
| `addAmountTreasury` | Deposits vesting tokens from the owner account |
| `addAmountLiquidityLocked` | Deposits liquidity tokens from the owner account |
| `userEntireVesting` | Creates a whitelist-based vesting state for a wallet |
| `claimAirdrop` | Claims all currently vested and unclaimed tokens |
| `updateLiquidityWithdrawAuth` | Changes the wallet authorized to withdraw liquidity |
| `withdrawFromLiquidity` | Withdraws currently unlocked liquidity once per UTC day |

## Prerequisites

- Rust and Cargo
- Solana CLI
- Anchor CLI 0.29.0
- Node.js and Yarn

Install JavaScript dependencies:

```bash
yarn install
```

## Program ID Note

The source declares:

```text
6i39BwJUfGjCHW4kAtnEEjv4AK7Vh7oNhkiiSAUkf8Rn
```

Before deploying or testing, ensure this ID matches `Anchor.toml`. The current `Anchor.toml` contains `5jicufDnsEAjC6kJj4VuWPMXqrZHwxcUERyTeUJJq5VN` for localnet.

After using the same program ID consistently, rebuild to generate the matching IDL and TypeScript types:

```bash
anchor build
```

To change the declared ID, run `anchor keys sync` and commit the resulting updates to `declare_id!`, `Anchor.toml`, and generated artifacts.

## Local Development

Configure a local validator:

```bash
solana-test-validator
```

In another terminal, deploy and test:

```bash
anchor deploy
anchor test
```

The test configuration uses `~/.config/solana/id.json` and the localnet cluster by default.

## Testing

Run the TypeScript test suite with:

```bash
yarn test
```

The repository includes tests for initialization, treasury funding, vesting start, liquidity funding, and Token-2022 transfer-fee operations.

Test data is environment-specific: mint, whitelist, wallet, and treasury addresses may need to be replaced or created before individual tests are run.

## Build Commands

Build the Rust program:

```bash
cargo build-sbf
```

Or use the Anchor build:

```bash
anchor build
```

Format Rust code:

```bash
cargo fmt
```

Check JavaScript formatting:

```bash
yarn lint
```

## Security Notes

- Treasury and liquidity totals are enforced by on-chain account limits and transfer checks.
- Start times are normalized to the beginning of a UTC day.
- Vesting and liquidity claims are limited to once per UTC day.
- The whitelist is hard-coded in the program and should be reviewed before deployment.
- Fixed allocation values are stored in base units, not human-readable token units.
- The program should be audited before mainnet use, especially around mint decimals, schedule rounding, and PDA seed derivation.
