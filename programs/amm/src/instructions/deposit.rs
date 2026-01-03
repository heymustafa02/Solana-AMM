use anchor_lang::prelude::*;
use anchor_spl::{
    token::{Mint, Token, TokenAccount, Transfer, mint_to, transfer},
    associated_token::AssociatedToken,
};
use crate::state::*;

#[derive(Accounts)]
#[instruction(amount: u64, max_x: u64, max_y: u64)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        constraint = user_x.mint == config.mint_x,
        constraint = user_x.owner == user.key(),
    )]
    pub user_x: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = user_y.mint == config.mint_y,
        constraint = user_y.owner == user.key(),
    )]
    pub user_y: Account<'info, TokenAccount>,

    #[account(
        address = config.mint_x,
    )]
    pub mint_x: Account<'info, Mint>,

    #[account(
        address = config.mint_y,
    )]
    pub mint_y: Account<'info, Mint>,

    #[account(
        mut,
        seeds = ["lp".as_bytes(), config.key().as_ref()],
        bump = config.lp_bump,
    )]
    pub mint_lp: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::authority = config,
    )]
    pub vault_x: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::authority = config,
    )]
    pub vault_y: Account<'info, TokenAccount>,

    #[account(
        seeds = ["config".as_bytes(), config.seed.to_le_bytes().as_ref()],
        bump = config.config_bump,
    )]
    pub config: Account<'info, Config>,

    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = mint_lp,
        associated_token::authority = user,
    )]
    pub user_lp: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Deposit>,
    amount: u64,
    max_x: u64,
    max_y: u64,
) -> Result<()> {
    // Make sure values are non-zero
    require!(amount > 0, ErrorCode::ZeroAmount);
    require!(max_x > 0, ErrorCode::ZeroAmount);
    require!(max_y > 0, ErrorCode::ZeroAmount);

    // Calculate deposit amounts
    let (x_amount, y_amount) = calculate_deposit_amounts(
        ctx.accounts.vault_x.amount,
        ctx.accounts.vault_y.amount,
        ctx.accounts.mint_lp.supply,
        amount,
        max_x,
        max_y,
    )?;

    // Ensure we don't exceed max amounts
    require!(x_amount <= max_x, ErrorCode::SlippageExceeded);
    require!(y_amount <= max_y, ErrorCode::SlippageExceeded);

    // Transfer tokens from user to pool
    transfer_tokens(
        ctx.accounts.user.to_account_info(),
        ctx.accounts.user_x.to_account_info(),
        ctx.accounts.vault_x.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        x_amount,
    )?;

    transfer_tokens(
        ctx.accounts.user.to_account_info(),
        ctx.accounts.user_y.to_account_info(),
        ctx.accounts.vault_y.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        y_amount,
    )?;

    // Mint LP tokens to the user
    let config = &ctx.accounts.config;
    let seeds = &[
        "config".as_bytes(),
        &config.seed.to_le_bytes(),
        &[config.config_bump],
    ];
    let signer = &[&seeds[..]];

    let cpi_accounts = anchor_spl::token::MintTo {
        mint: ctx.accounts.mint_lp.to_account_info(),
        to: ctx.accounts.user_lp.to_account_info(),
        authority: config.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
    
    mint_to(cpi_ctx, amount)?;

    msg!("Deposited {} X and {} Y tokens, minted {} LP tokens", x_amount, y_amount, amount);
    Ok(())
}

fn calculate_deposit_amounts(
    vault_x_amount: u64,
    vault_y_amount: u64,
    lp_supply: u64,
    lp_amount: u64,
    max_x: u64,
    max_y: u64,
) -> Result<(u64, u64)> {
    // First deposit case
    if vault_x_amount == 0 && vault_y_amount == 0 {
        // For first deposit, we accept any ratio but use the square root
        // Square root of max_x * max_y must equal lp_amount
        // Since we just accept any first deposit, we use the max amounts directly
        return Ok((max_x, max_y));
    }

    // Normal case: calculate based on existing ratio
    // x_amount = lp_amount * vault_x_amount / lp_supply
    let x_amount = lp_amount
        .checked_mul(vault_x_amount)
        .ok_or(ErrorCode::MathOverflow)?
        .checked_div(lp_supply)
        .ok_or(ErrorCode::MathOverflow)?;

    // y_amount = lp_amount * vault_y_amount / lp_supply
    let y_amount = lp_amount
        .checked_mul(vault_y_amount)
        .ok_or(ErrorCode::MathOverflow)?
        .checked_div(lp_supply)
        .ok_or(ErrorCode::MathOverflow)?;

    Ok((x_amount, y_amount))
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
} 