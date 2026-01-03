import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Amm } from "../target/types/amm";
import { 
  TOKEN_PROGRAM_ID, 
  createMint, 
  createAssociatedTokenAccount,
  mintTo
} from "@solana/spl-token";
import { PublicKey } from "@solana/web3.js";
import { assert } from "chai";
import BN from "bn.js";

describe("Turbin3 AMM", () => {
  // Configure the client to use the local cluster
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Amm as Program<Amm>;
  
  // Generate a random seed for this test run
  const seed = new BN(Math.floor(Math.random() * 1000000));
  
  // Fee in basis points (0.3%)
  const fee = 30;
  
  // Test accounts
  let mintX: PublicKey;
  let mintY: PublicKey;
  let mintLp: PublicKey;
  let vaultX: PublicKey;
  let vaultY: PublicKey;
  let userX: PublicKey;
  let userY: PublicKey;
  let userLp: PublicKey;
  let config: PublicKey;
  
  // Initialize mints and accounts
  before(async () => {
    // Create token mints
    mintX = await createMint(
      provider.connection,
      provider.wallet.payer,
      provider.wallet.publicKey,
      provider.wallet.publicKey,
      9 // 9 decimals
    );
    
    mintY = await createMint(
      provider.connection,
      provider.wallet.payer,
      provider.wallet.publicKey,
      provider.wallet.publicKey,
      9 // 9 decimals
    );
    
    // Create user token accounts
    userX = await createAssociatedTokenAccount(
      provider.connection,
      provider.wallet.payer,
      mintX,
      provider.wallet.publicKey
    );
    
    userY = await createAssociatedTokenAccount(
      provider.connection,
      provider.wallet.payer,
      mintY,
      provider.wallet.publicKey
    );
    
    // Mint tokens to user
    await mintTo(
      provider.connection,
      provider.wallet.payer,
      mintX,
      userX,
      provider.wallet.publicKey,
      1000000000 // 1000 tokens with 9 decimals
    );
    
    await mintTo(
      provider.connection,
      provider.wallet.payer,
      mintY,
      userY,
      provider.wallet.publicKey,
      1000000000 // 1000 tokens with 9 decimals
    );
    
    // Derive config address
    [config] = await PublicKey.findProgramAddressSync(
      [Buffer.from("config"), seed.toArrayLike(Buffer, "le", 8)],
      program.programId
    );
    
    // Derive LP mint address
    [mintLp] = await PublicKey.findProgramAddressSync(
      [Buffer.from("lp"), config.toBuffer()],
      program.programId
    );
  });
  
  it("Initializes a liquidity pool", async () => {
    // Calculate vault addresses
    vaultX = await anchor.utils.token.associatedAddress({
      mint: mintX,
      owner: config
    });
    
    vaultY = await anchor.utils.token.associatedAddress({
      mint: mintY,
      owner: config
    });
    
    // Initialize the pool
    await program.methods
      .initialize(
        seed,
        fee,
        null // No authority
      )
      .accounts({
        initializer: provider.wallet.publicKey,
        mintX: mintX,
        mintY: mintY,
        mintLp: mintLp,
        vaultX: vaultX,
        vaultY: vaultY,
        config: config,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();
      
    // Verify config
    const configAccount = await program.account.config.fetch(config);
    assert.equal(configAccount.seed.toString(), seed.toString());
    assert.equal(configAccount.fee, fee);
    assert.deepEqual(configAccount.mintX, mintX);
    assert.deepEqual(configAccount.mintY, mintY);
  });
  
  it("Deposits liquidity", async () => {
    // Calculate user LP address
    userLp = await anchor.utils.token.associatedAddress({
      mint: mintLp,
      owner: provider.wallet.publicKey
    });
    
    // LP amount to mint (first deposit, square root of amounts)
    const lpAmount = 100000000; // 100 tokens with 9 decimals
    const amountX = 100000000; // 100 tokens with 9 decimals
    const amountY = 100000000; // 100 tokens with 9 decimals
    
    // Deposit liquidity
    await program.methods
      .deposit(
        new BN(lpAmount),
        new BN(amountX),
        new BN(amountY)
      )
      .accounts({
        user: provider.wallet.publicKey,
        userX: userX,
        userY: userY,
        mintX: mintX,
        mintY: mintY,
        mintLp: mintLp,
        vaultX: vaultX,
        vaultY: vaultY,
        config: config,
        userLp: userLp,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();
      
    // Verify LP tokens minted
    const lpBalance = await provider.connection.getTokenAccountBalance(userLp);
    assert.equal(lpBalance.value.amount, lpAmount.toString());
  });
  
  it("Swaps tokens", async () => {
    // Swap parameters
    const amountIn = 10000000; // 10 tokens with 9 decimals
    const minAmountOut = 9000000; // 9 tokens with 9 decimals (expecting some slippage)
    
    // Get initial balances
    const initialUserXBalance = await provider.connection.getTokenAccountBalance(userX);
    const initialUserYBalance = await provider.connection.getTokenAccountBalance(userY);
    
    // Swap X for Y
    await program.methods
      .swap(
        new BN(amountIn),
        new BN(minAmountOut)
      )
      .accounts({
        user: provider.wallet.publicKey,
        userSource: userX,
        userDestination: userY,
        sourceMint: mintX,
        destinationMint: mintY,
        vaultSource: vaultX,
        vaultDestination: vaultY,
        vaultX: vaultX,
        vaultY: vaultY,
        config: config,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();
      
    // Verify balances changed
    const finalUserXBalance = await provider.connection.getTokenAccountBalance(userX);
    const finalUserYBalance = await provider.connection.getTokenAccountBalance(userY);
    
    // User X balance should decrease by amountIn
    assert(new BN(initialUserXBalance.value.amount).sub(new BN(finalUserXBalance.value.amount)).eq(new BN(amountIn)));
    
    // User Y balance should increase by at least minAmountOut
    assert(new BN(finalUserYBalance.value.amount).sub(new BN(initialUserYBalance.value.amount)).gte(new BN(minAmountOut)));
  });
  
  it("Withdraws liquidity", async () => {
    // Withdraw parameters
    const lpAmount = 50000000; // 50 tokens with 9 decimals (half of deposit)
    const minAmountX = 45000000; // 45 tokens with 9 decimals (expecting some fees to have been taken)
    const minAmountY = 45000000; // 45 tokens with 9 decimals (expecting some fees to have been taken)
    
    // Get initial balances
    const initialUserLpBalance = await provider.connection.getTokenAccountBalance(userLp);
    const initialUserXBalance = await provider.connection.getTokenAccountBalance(userX);
    const initialUserYBalance = await provider.connection.getTokenAccountBalance(userY);
    
    // Withdraw liquidity
    await program.methods
      .withdraw(
        new BN(lpAmount),
        new BN(minAmountX),
        new BN(minAmountY)
      )
      .accounts({
        user: provider.wallet.publicKey,
        userX: userX,
        userY: userY,
        userLp: userLp,
        mintX: mintX,
        mintY: mintY,
        mintLp: mintLp,
        vaultX: vaultX,
        vaultY: vaultY,
        config: config,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();
      
    // Verify LP tokens burned
    const finalUserLpBalance = await provider.connection.getTokenAccountBalance(userLp);
    assert(new BN(initialUserLpBalance.value.amount).sub(new BN(finalUserLpBalance.value.amount)).eq(new BN(lpAmount)));
    
    // Verify tokens received
    const finalUserXBalance = await provider.connection.getTokenAccountBalance(userX);
    const finalUserYBalance = await provider.connection.getTokenAccountBalance(userY);
    
    assert(new BN(finalUserXBalance.value.amount).sub(new BN(initialUserXBalance.value.amount)).gte(new BN(minAmountX)));
    assert(new BN(finalUserYBalance.value.amount).sub(new BN(initialUserYBalance.value.amount)).gte(new BN(minAmountY)));
  });
}); 