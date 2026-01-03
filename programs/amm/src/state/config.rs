use anchor_lang::prelude::*;

#[account]
pub struct Config {
    pub seed: u64,                // Random seed for generating the PDA
    pub authority: Option<Pubkey>, // Optional authority for privileged operations
    pub mint_x: Pubkey,           // Address of token X mint
    pub mint_y: Pubkey,           // Address of token Y mint
    pub fee: u16,                 // Fee percentage (basis points)
    pub locked: bool,             // Whether the pool is locked
    pub config_bump: u8,          // Bump seed for config PDA
    pub lp_bump: u8,              // Bump seed for LP token mint PDA
} 