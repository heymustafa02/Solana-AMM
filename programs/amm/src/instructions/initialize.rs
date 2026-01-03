use anchor_lang::prelude::*;
use anchor_spl::{
    token::{Mint, Token, TokenAccount},
    associated_token::AssociatedToken,
};
use crate::state::*;

#[derive(Accounts)]
#[instruction(seed: u64, fee: u16, authority: Option<Pubkey>)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub initializer: Signer<'info>,

    pub mint_x: Account<'info, Mint>,
    pub mint_y: Account<'info, Mint>,

    #[account(
        init,
        payer = initializer,
        seeds = ["lp".as_bytes(), config.key().as_ref()],
        bump,
        mint::decimals = 9,
        mint::authority = config,
    )]
    pub mint_lp: Account<'info, Mint>,

    #[account(
        init,
        payer = initializer,
        associated_token::mint = mint_x,
        associated_token::authority = config,
    )]
    pub vault_x: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = initializer,
        associated_token::mint = mint_y,
        associated_token::authority = config,
    )]
    pub vault_y: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = initializer,
        seeds = ["config".as_bytes(), seed.to_le_bytes().as_ref()],
        bump,
        space = 8 + std::mem::size_of::<Config>(),
    )]
    pub config: Account<'info, Config>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Initialize>,
    seed: u64,
    fee: u16,
    authority: Option<Pubkey>,
) -> Result<()> {
    // Validate fee (e.g., max 10%)
    require!(fee <= 1000, ErrorCode::InvalidFee);

    // Make sure X and Y mints are different
    require!(ctx.accounts.mint_x.key() != ctx.accounts.mint_y.key(), ErrorCode::SameTokenMints);

    // Initialize config
    let config = &mut ctx.accounts.config;
    config.seed = seed;
    config.authority = authority;
    config.mint_x = ctx.accounts.mint_x.key();
    config.mint_y = ctx.accounts.mint_y.key();
    config.fee = fee;
    config.locked = false;
    config.config_bump = ctx.bumps.config;
    config.lp_bump = ctx.bumps.mint_lp;

    msg!("Initialized AMM pool for tokens {} and {}", config.mint_x, config.mint_y);
    Ok(())
}

#[error_code]
pub enum ErrorCode {
    #[msg("Fee must be less than or equal to 10% (1000 basis points)")]
    InvalidFee,
    #[msg("Token X and Y mints must be different")]
    SameTokenMints,
} 