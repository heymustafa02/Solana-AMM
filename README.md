# Turbin3 AMM

Turbin3 is an Automated Market Maker (AMM) protocol built on the Solana blockchain. It enables decentralized token swapping with low fees and high efficiency, leveraging Solana's high throughput and low transaction costs.

## Features

- Create liquidity pools between any two SPL tokens
- Provide liquidity by depositing token pairs
- Earn fees from token swaps
- Swap tokens with minimal slippage
- Withdraw liquidity when needed

## Prerequisites

- [Node.js](https://nodejs.org/) (v16 or higher)
- [Rust](https://www.rust-lang.org/tools/install)
- [Solana CLI](https://docs.solanalabs.com/cli/install)
- [Anchor](https://www.anchor-lang.com/docs/installation)

## Setup

1. Clone the repository:
   ```bash
   git clone https://github.com/wirapratamaz/turbin3-amm.git
   cd turbin3-amm
   ```

2. Install dependencies:
   ```bash
   npm install
   ```

3. Build the program:
   ```bash
   anchor build
   ```

4. Update Program ID:
   - Copy the generated program ID from the build output
   - Update it in `programs/amm/src/lib.rs` in the `declare_id!` macro
   - Update it in `Anchor.toml` under `[programs.localnet]`

## Development

1. Start a local Solana validator:
   ```bash
   solana-test-validator
   ```

2. Deploy the program:
   ```bash
   anchor deploy
   ```

3. Run tests:
   ```bash
   ANCHOR_PROVIDER_URL=http://localhost:8899 ANCHOR_WALLET=~/.config/solana/id.json npm run test
   ```

## Testing Workflow

Here's a detailed walkthrough of the testing process:

1. Ensure your Cargo.toml in the program folder has the idl-build feature:
   ```toml
   [features]
   no-entrypoint = []
   no-idl = []
   no-log-ix-name = []
   cpi = ["no-entrypoint"]
   default = []
   idl-build = ["anchor-lang/idl-build", "anchor-spl/idl-build"]
   ```

2. Build the program:
   ```bash
   anchor build
   ```

3. Start a local validator in a separate terminal:
   ```bash
   solana-test-validator
   ```

4. Deploy the program to the local validator:
   ```bash
   anchor deploy
   ```

5. Update the program ID in both places:
   - In `programs/amm/src/lib.rs`: `declare_id!("YOUR_PROGRAM_ID");`
   - In `Anchor.toml`: `amm = "YOUR_PROGRAM_ID"`

6. Rebuild and redeploy the program:
   ```bash
   anchor build && anchor deploy
   ```

7. Run the tests with proper environment variables:
   ```bash
   ANCHOR_PROVIDER_URL=http://localhost:8899 ANCHOR_WALLET=~/.config/solana/id.json npm run test
   ```

### Test Results

When the tests are run successfully, you should see output similar to:

```
> turbin3-amm@0.1.0 test
> ts-mocha -p ./tsconfig.json -t 1000000 tests/**/*.ts

  Turbin3 AMM
    ✔ Initializes a liquidity pool (464ms)
    ✔ Deposits liquidity (445ms)
    ✔ Swaps tokens (454ms)
    ✔ Withdraws liquidity (459ms)

  Type Check
    ✔ Can use imported types

  5 passing (4s)
```

This confirms that all the core AMM functionality is working correctly:
- Pool initialization
- Liquidity deposit
- Token swapping
- Liquidity withdrawal

### Troubleshooting

- If you see errors about missing program, ensure you've deployed the program and updated the program ID in both files.
- If you see errors about IDL build, make sure your Cargo.toml includes the `idl-build` feature.
- If tests fail with token account errors, ensure your local validator is running.

## Program Architecture

### Instructions

The AMM provides four main instructions:

1. **Initialize** - Create a new liquidity pool between two tokens
   ```typescript
   await program.methods
     .initialize(
       seed,           // Random seed for generating PDAs
       feeInBps,       // Fee in basis points (e.g., 30 = 0.3%)
       authority       // Optional authority for privileged operations
     )
     .accounts({...})
     .rpc();
   ```

2. **Deposit** - Add liquidity to a pool
   ```typescript
   await program.methods
     .deposit(
       lpAmount,       // Desired amount of LP tokens
       maxAmountX,     // Maximum amount of token X to deposit
       maxAmountY      // Maximum amount of token Y to deposit
     )
     .accounts({...})
     .rpc();
   ```

3. **Swap** - Exchange one token for another
   ```typescript
   await program.methods
     .swap(
       amountIn,           // Amount of tokens to swap in
       minimumAmountOut    // Minimum amount to receive
     )
     .accounts({...})
     .rpc();
   ```

4. **Withdraw** - Remove liquidity from a pool
   ```typescript
   await program.methods
     .withdraw(
       lpAmount,           // Amount of LP tokens to burn
       minimumAmountX,     // Minimum amount of token X to receive
       minimumAmountY      // Minimum amount of token Y to receive
     )
     .accounts({...})
     .rpc();
   ```

### Core Mathematical Formula

The AMM uses the constant product formula: `x * y = k`

When swapping dx amount of token X for token Y:
```
(x + dx)(y - dy) = xy
```

Solving for dy (amount of token Y received):
```
dy = y * dx / (x + dx)
```

After applying the fee (fee_bps in basis points):
```
dx_with_fee = dx * (1 - fee_bps/10000)
dy = y * dx_with_fee / (x + dx_with_fee)
```

## AMM Flow Sequence Diagram

The following diagram illustrates the interaction flow for the main operations in the AMM:

```mermaid
sequenceDiagram
    participant User
    participant AMM as Turbin3 AMM Program
    participant TokenProgram as SPL Token Program
    participant Accounts as On-chain Accounts

    %% Initialize Pool
    User->>AMM: initialize(seed, fee, authority)
    AMM->>Accounts: Create Config PDA
    AMM->>TokenProgram: Create LP Token Mint
    AMM->>TokenProgram: Create Token Vaults
    AMM-->>User: Pool Initialized

    %% Deposit Liquidity
    User->>AMM: deposit(amount, max_x, max_y)
    AMM->>Accounts: Verify Pool Config
    AMM->>TokenProgram: Transfer Token X from User
    AMM->>TokenProgram: Transfer Token Y from User
    AMM->>TokenProgram: Mint LP Tokens to User
    AMM-->>User: Liquidity Added

    %% Swap Tokens
    User->>AMM: swap(amount_in, minimum_amount_out)
    AMM->>Accounts: Calculate Swap Result (x*y=k)
    AMM->>Accounts: Apply Fees
    AMM->>TokenProgram: Transfer Token In from User
    AMM->>TokenProgram: Transfer Token Out to User
    AMM-->>User: Swap Completed

    %% Withdraw Liquidity
    User->>AMM: withdraw(lp_amount, min_x, min_y)
    AMM->>Accounts: Calculate Proportional Shares
    AMM->>TokenProgram: Burn LP Tokens
    AMM->>TokenProgram: Transfer Token X to User
    AMM->>TokenProgram: Transfer Token Y to User
    AMM-->>User: Liquidity Withdrawn
```

## Security Considerations

- Slippage protection on all operations
- Arithmetic overflow protection
- PDA authority for secure token management
- Input validation for all parameters

## License

This project is licensed under the MIT License - see the LICENSE file for details. 