use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount, Transfer, transfer, burn};
use crate::state::*;

#[derive(Accounts)]
#[instruction(lp_amount: u64, minimum_amount_x: u64, minimum_amount_y: u64)]
pub struct Withdraw<'info> {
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
        mut,
        constraint = user_lp.mint == mint_lp.key(),
        constraint = user_lp.owner == user.key(),
    )]
    pub user_lp: Account<'info, TokenAccount>,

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

    pub token_program: Program<'info, Token>,
}

pub fn handler(
    ctx: Context<Withdraw>,
    lp_amount: u64,
    minimum_amount_x: u64,
    minimum_amount_y: u64,
) -> Result<()> {
    // Make sure values are non-zero
    require!(lp_amount > 0, ErrorCode::ZeroAmount);

    // Calculate withdrawal amounts based on LP token share
    let x_amount = calculate_withdrawal_amount(
        lp_amount,
        ctx.accounts.vault_x.amount,
        ctx.accounts.mint_lp.supply,
    )?;

    let y_amount = calculate_withdrawal_amount(
        lp_amount,
        ctx.accounts.vault_y.amount,
        ctx.accounts.mint_lp.supply,
    )?;

    // Check slippage tolerance
    require!(x_amount >= minimum_amount_x, ErrorCode::SlippageExceeded);
    require!(y_amount >= minimum_amount_y, ErrorCode::SlippageExceeded);

    // Burn LP tokens
    let cpi_accounts = anchor_spl::token::Burn {
        mint: ctx.accounts.mint_lp.to_account_info(),
        from: ctx.accounts.user_lp.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    
    burn(cpi_ctx, lp_amount)?;

    // Transfer tokens from vaults to user
    let config = &ctx.accounts.config;
    let seeds = &[
        "config".as_bytes(),
        &config.seed.to_le_bytes(),
        &[config.config_bump],
    ];
    let signer = &[&seeds[..]];

    // Transfer token X
    let cpi_accounts = Transfer {
        from: ctx.accounts.vault_x.to_account_info(),
        to: ctx.accounts.user_x.to_account_info(),
        authority: config.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
    
    transfer(cpi_ctx, x_amount)?;

    // Transfer token Y
    let cpi_accounts = Transfer {
        from: ctx.accounts.vault_y.to_account_info(),
        to: ctx.accounts.user_y.to_account_info(),
        authority: config.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
    
    transfer(cpi_ctx, y_amount)?;

    msg!("Burned {} LP tokens, withdrew {} X and {} Y tokens", lp_amount, x_amount, y_amount);
    Ok(())
}

fn calculate_withdrawal_amount(
    lp_amount: u64,
    vault_amount: u64,
    lp_supply: u64,
) -> Result<u64> {
    // Calculate proportional amount: vault_amount * lp_amount / lp_supply
    let numerator = (vault_amount as u128)
        .checked_mul(lp_amount as u128)
        .ok_or(ErrorCode::MathOverflow)?;

    let amount = numerator
        .checked_div(lp_supply as u128)
        .ok_or(ErrorCode::MathOverflow)?;

    // Ensure we don't overflow u64
    require!(amount <= u64::MAX as u128, ErrorCode::MathOverflow);
    
    Ok(amount as u64)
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