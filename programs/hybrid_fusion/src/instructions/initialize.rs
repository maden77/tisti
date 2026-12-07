//! `initialize`: one-time setup of the global config PDA.

use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

use crate::constants::*;
use crate::error::HybridFusionError;
use crate::events::*;
use crate::state::FusionConfig;

#[derive(Accounts)]
pub struct Initialize<'info> {
    /// Payer and initial protocol admin.
    #[account(mut)]
    pub admin: Signer<'info>,

    /// Global config PDA (seeds: `[SEED_CONFIG]`).
    #[account(
        init,
        payer = admin,
        space = 8 + FusionConfig::INIT_SPACE,
        seeds = [SEED_CONFIG],
        bump,
    )]
    pub config: Account<'info, FusionConfig>,

    /// Token users burn.
    pub input_mint: Account<'info, Mint>,

    /// Token the program mints; authority must be the mint-authority PDA.
    pub output_mint: Account<'info, Mint>,

    /// CHECK: validated against `output_mint.mint_authority` in the handler.
    #[account(seeds = [SEED_MINT_AUTHORITY], bump)]
    pub mint_authority: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Initialize>,
    ratio_numerator: u64,
    ratio_denominator: u64,
    fee_bps: u16,
    fee_recipient: Pubkey,
) -> Result<()> {
    // ---- Parameter validation -------------------------------------------------
    require!(ratio_numerator > 0 && ratio_denominator > 0, HybridFusionError::InvalidRatio);
    require!(fee_bps <= MAX_FEE_BPS, HybridFusionError::InvalidFeeBps);
    require!(fee_recipient != Pubkey::default(), HybridFusionError::InvalidFeeRecipient);
    require!(
        ctx.accounts.input_mint.key() != ctx.accounts.output_mint.key(),
        HybridFusionError::SameMint
    );

    // The output mint must be controlled by our PDA so that only this program
    // can mint new supply.
    let expected_mint_authority = ctx.accounts.mint_authority.key();
    require!(
        ctx.accounts.output_mint.mint_authority.as_ref()
            == Some(&expected_mint_authority).into(),
        HybridFusionError::InvalidMintAuthority
    );

    // ---- Persist config -------------------------------------------------------
    let config = &mut ctx.accounts.config;
    config.admin = ctx.accounts.admin.key();
    config.input_mint = ctx.accounts.input_mint.key();
    config.output_mint = ctx.accounts.output_mint.key();
    config.mint_authority_bump = ctx.bumps.mint_authority;
    config.fee_bps = fee_bps;
    config.fee_recipient = fee_recipient;
    config.ratio_numerator = ratio_numerator;
    config.ratio_denominator = ratio_denominator;
    config.paused = false;
    config.total_fused_input = 0;
    config.total_minted_output = 0;
    config.total_fees_minted = 0;
    config.bump = ctx.bumps.config;

    emit!(ConfigInitialized {
        admin: config.admin,
        output_mint: config.output_mint,
        input_mint: config.input_mint,
        fee_bps,
        ratio_numerator,
        ratio_denominator,
    });

    Ok(())
}
