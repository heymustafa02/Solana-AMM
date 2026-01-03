use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount, Transfer, transfer};
use crate::state::*;

#[derive(Accounts)]
#[instruction(amount_in: u64, minimum_amount_out: u64)]
pub struct Swap<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        constraint = user_source.owner == user.key(),
        constraint = user_source.mint == source_mint.key(),
    )]
    pub user_source: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = user_destination.owner == user.key(),
        constraint = user_destination.mint == destination_mint.key(),
    )]
    pub user_destination: Account<'info, TokenAccount>,

    #[account(
        address = if vault_source.key() == vault_x.key() { config.mint_x } else { config.mint_y },
    )]
    pub source_mint: Account<'info, Mint>,

    #[account(
        address = if vault_destination.key() == vault_x.key() { config.mint_x } else { config.mint_y },
    )]
    pub destination_mint: Account<'info, Mint>,

    #[account(
        mut,
        constraint = (vault_source.key() == vault_x.key() && vault_destination.key() == vault_y.key()) ||
                    (vault_source.key() == vault_y.key() && vault_destination.key() == vault_x.key()),
    )]
    pub vault_source: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = (vault_source.key() == vault_x.key() && vault_destination.key() == vault_y.key()) ||
                    (vault_source.key() == vault_y.key() && vault_destination.key() == vault_x.key()),
    )]
    pub vault_destination: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = config.mint_x,
        associated_token::authority = config,
    )]
    pub vault_x: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = config.mint_y,
        associated_token::authority = config,
    )]
    pub vault_y: Account<'info, TokenAccount>,

    #[account(
        seeds = ["config".as_bytes(), config.seed.to_le_bytes().as_ref()],
        bump = config.config_bump,
    )]
    pub config: Account<'info, Config>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(
    ctx: Context<Swap>,
    amount_in: u64,
    minimum_amount_out: u64,
) -> Result<()> {
    // Make sure values are non-zero
    require!(amount_in > 0, ErrorCode::ZeroAmount);
    require!(minimum_amount_out > 0, ErrorCode::ZeroAmount);

    // Check vault amounts
    let source_amount = ctx.accounts.vault_source.amount;
    let destination_amount = ctx.accounts.vault_destination.amount;
    
    require!(source_amount > 0 && destination_amount > 0, ErrorCode::InsufficientLiquidity);

    // Calculate swap result using constant product formula
    let amount_out = calculate_swap_output(
        amount_in,
        source_amount,
        destination_amount,
        ctx.accounts.config.fee,
    )?;

    // Check slippage tolerance
    require!(amount_out >= minimum_amount_out, ErrorCode::SlippageExceeded);

    // Transfer tokens from user to source vault
    transfer_tokens(
        ctx.accounts.user.to_account_info(),
        ctx.accounts.user_source.to_account_info(),
        ctx.accounts.vault_source.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        amount_in,
    )?;

    // Transfer tokens from destination vault to user
    let config = &ctx.accounts.config;
    let seeds = &[
        "config".as_bytes(),
        &config.seed.to_le_bytes(),
        &[config.config_bump],
    ];
    let signer = &[&seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.vault_destination.to_account_info(),
        to: ctx.accounts.user_destination.to_account_info(),
        authority: config.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
    
    transfer(cpi_ctx, amount_out)?;

    msg!("Swapped {} tokens for {}", amount_in, amount_out);
    Ok(())
}

fn calculate_swap_output(
    amount_in: u64,
    source_amount: u64,
    destination_amount: u64,
    fee_bps: u16,
) -> Result<u64> {
    // Apply fee
    let fee_factor = (10000 - fee_bps) as u128;
    let amount_in_with_fee = (amount_in as u128)
        .checked_mul(fee_factor)
        .ok_or(ErrorCode::MathOverflow)?
        .checked_div(10000)
        .ok_or(ErrorCode::MathOverflow)?;

    // Calculate output using constant product formula: x * y = k
    // (source_amount + amount_in_with_fee) * (destination_amount - amount_out) = source_amount * destination_amount
    // Solving for amount_out:
    // amount_out = destination_amount - (source_amount * destination_amount) / (source_amount + amount_in_with_fee)
    // Simplified: amount_out = destination_amount * amount_in_with_fee / (source_amount + amount_in_with_fee)

    let numerator = (destination_amount as u128)
        .checked_mul(amount_in_with_fee)
        .ok_or(ErrorCode::MathOverflow)?;

    let denominator = (source_amount as u128)
        .checked_add(amount_in_with_fee)
        .ok_or(ErrorCode::MathOverflow)?;

    let amount_out = numerator
        .checked_div(denominator)
        .ok_or(ErrorCode::MathOverflow)?;

    // Ensure we don't overflow u64
    require!(amount_out <= u64::MAX as u128, ErrorCode::MathOverflow);
    
    Ok(amount_out as u64)
}

fn transfer_tokens<'a>(
    authority: AccountInfo<'a>,
    source: AccountInfo<'a>,
    destination: AccountInfo<'a>,
    token_program: AccountInfo<'a>,
    amount: u64,
) -> Result<()> {
    let cpi_accounts = Transfer {
        from: source,
        to: destination,
        authority: authority,
    };

    let cpi_ctx = CpiContext::new(token_program, cpi_accounts);
    transfer(cpi_ctx, amount)
}

#[error_code]
pub enum ErrorCode {
    #[msg("Amount must be greater than zero")]
    ZeroAmount,
    #[msg("Slippage tolerance exceeded")]
    SlippageExceeded,
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Insufficient liquidity")]
    InsufficientLiquidity,
} 