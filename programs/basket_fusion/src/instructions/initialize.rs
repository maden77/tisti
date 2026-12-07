//! `initialize`: one-time setup of the basket config PDA and recipe.

use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

use crate::constants::*;
use crate::error::BasketError;
use crate::events::*;
use crate::state::BasketConfig;

#[derive(Accounts)]
pub struct Initialize<'info> {
    /// Payer and initial protocol admin.
    #[account(mut)]
    pub admin: Signer<'info>,

    /// Global config PDA (seeds: `[SEED_CONFIG]`).
    #[account(
        init,
        payer = admin,
        space = 8 + BasketConfig::INIT_SPACE,
        seeds = [SEED_CONFIG],
        bump,
    )]
    pub config: Account<'info, BasketConfig>,

    /// Reserve token A.
    pub mint_a: Account<'info, Mint>,

    /// Reserve token B.
    pub mint_b: Account<'info, Mint>,

    /// Basket receipt token; authority must be the mint-authority PDA.
    pub basket_mint: Account<'info, Mint>,

    /// CHECK: validated against `basket_mint.mint_authority` in the handler.
    #[account(seeds = [SEED_MINT_AUTHORITY], bump)]
    pub mint_authority: UncheckedAccount<'info>,

    /// CHECK: PDA controlling the two reserve vault ATAs; bump persisted.
    #[account(seeds = [SEED_VAULT_AUTHORITY], bump)]
    pub vault_authority: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Initialize>,
    ratio_a: u64,
    ratio_b: u64,
    fee_bps: u16,
    fee_recipient: Pubkey,
) -> Result<()> {
    require!(ratio_a > 0 && ratio_b > 0, BasketError::InvalidRatio);
    require!(fee_bps <= MAX_FEE_BPS, BasketError::InvalidFeeBps);
    require!(fee_recipient != Pubkey::default(), BasketError::InvalidFeeRecipient);

    let a = ctx.accounts.mint_a.key();
    let b = ctx.accounts.mint_b.key();
    let c = ctx.accounts.basket_mint.key();
    require_keys_neq!(a, b, BasketError::SameMint);
    require_keys_neq!(a, c, BasketError::SameMint);
    require_keys_neq!(b, c, BasketError::SameMint);

    require!(
        ctx.accounts.basket_mint.mint_authority.as_ref()
            == Some(&ctx.accounts.mint_authority.key()).into(),
        BasketError::InvalidMintAuthority
    );

    let config = &mut ctx.accounts.config;
    config.admin = ctx.accounts.admin.key();
    config.mint_a = a;
    config.mint_b = b;
    config.basket_mint = c;
    config.mint_authority_bump = ctx.bumps.mint_authority;
    config.vault_authority_bump = ctx.bumps.vault_authority;
    config.fee_recipient = fee_recipient;
    config.ratio_a = ratio_a;
    config.ratio_b = ratio_b;
    config.fee_bps = fee_bps;
    config.paused = false;
    config.total_c_supply = 0;
    config.total_deposited_a = 0;
    config.total_deposited_b = 0;
    config.total_fees_minted = 0;
    config.deposit_count = 0;
    config.redeem_count = 0;
    config.bump = ctx.bumps.config;

    emit!(BasketInitialized {
        admin: config.admin,
        mint_a: a,
        mint_b: b,
        basket_mint: c,
        ratio_a,
        ratio_b,
        fee_bps,
        fee_recipient,
    });

    Ok(())
}
