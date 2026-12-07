//! Admin-only configuration instructions: ratio, fee, recipient, admin role,
//! and the pause switch. All handlers require `config.admin == admin.key()`.

use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error::HybridFusionError;
use crate::events::*;
use crate::state::FusionConfig;

/// Shared accounts for every admin configuration change.
#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CONFIG],
        bump = config.bump,
    )]
    pub config: Account<'info, FusionConfig>,
}

fn require_admin(config: &FusionConfig, admin: &Signer) -> Result<()> {
    require_keys_eq!(config.admin, admin.key(), HybridFusionError::UnauthorizedAdmin);
    Ok(())
}

/// Update `output = input * ratio_numerator / ratio_denominator`.
pub fn set_ratio(
    ctx: Context<UpdateConfig>,
    ratio_numerator: u64,
    ratio_denominator: u64,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(ratio_numerator > 0 && ratio_denominator > 0, HybridFusionError::InvalidRatio);

    config.ratio_numerator = ratio_numerator;
    config.ratio_denominator = ratio_denominator;

    emit!(RatioUpdated {
        admin: ctx.accounts.admin.key(),
        ratio_numerator,
        ratio_denominator,
    });
    Ok(())
}

/// Update the protocol fee in basis points (0..=10000).
pub fn set_fee_bps(ctx: Context<UpdateConfig>, fee_bps: u16) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(fee_bps <= MAX_FEE_BPS, HybridFusionError::InvalidFeeBps);

    let old_fee_bps = config.fee_bps;
    config.fee_bps = fee_bps;

    emit!(FeeBpsUpdated {
        admin: ctx.accounts.admin.key(),
        old_fee_bps,
        new_fee_bps: fee_bps,
    });
    Ok(())
}

/// Update the fee recipient (owner of the fee ATA).
pub fn set_fee_recipient(ctx: Context<UpdateConfig>, fee_recipient: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(fee_recipient != Pubkey::default(), HybridFusionError::InvalidFeeRecipient);

    let old_recipient = config.fee_recipient;
    config.fee_recipient = fee_recipient;

    emit!(FeeRecipientUpdated {
        admin: ctx.accounts.admin.key(),
        old_recipient,
        new_recipient: fee_recipient,
    });
    Ok(())
}

/// Transfer the admin role to a new pubkey (two-party ownership change; the
/// old admin must sign the transfer).
pub fn set_admin(ctx: Context<UpdateConfig>, new_admin: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(new_admin != Pubkey::default(), HybridFusionError::InvalidAdmin);
    require_keys_neq!(new_admin, config.admin, HybridFusionError::InvalidAdmin);

    let old_admin = config.admin;
    config.admin = new_admin;

    emit!(AdminTransferred {
        old_admin,
        new_admin,
    });
    Ok(())
}

/// Pause all `fusion_burn_mint` calls.
pub fn pause(ctx: Context<UpdateConfig>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(!config.paused, HybridFusionError::AlreadyPaused);

    config.paused = true;

    emit!(PauseToggled {
        admin: ctx.accounts.admin.key(),
        paused: true,
    });
    Ok(())
}

/// Resume `fusion_burn_mint` calls.
pub fn unpause(ctx: Context<UpdateConfig>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(config.paused, HybridFusionError::NotPaused);

    config.paused = false;

    emit!(PauseToggled {
        admin: ctx.accounts.admin.key(),
        paused: false,
    });
    Ok(())
}
