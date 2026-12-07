//! Admin instructions shared behind the `UpdateConfig` account set.

use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error::BasketError;
use crate::events::*;
use crate::state::BasketConfig;

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    /// Caller; must equal `config.admin`.
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CONFIG],
        bump = config.bump,
    )]
    pub config: Account<'info, BasketConfig>,
}

fn require_admin(config: &BasketConfig, signer: &Signer) -> Result<()> {
    require_keys_eq!(config.admin, signer.key(), BasketError::UnauthorizedAdmin);
    Ok(())
}

pub fn set_recipe(ctx: Context<UpdateConfig>, ratio_a: u64, ratio_b: u64) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(config.paused, BasketError::ProtocolPaused);
    require!(
        config.total_c_supply == 0 && config.total_deposited_a == 0 && config.total_deposited_b == 0,
        BasketError::SupplyNonZero
    );
    require!(ratio_a > 0 && ratio_b > 0, BasketError::InvalidRatio);

    config.ratio_a = ratio_a;
    config.ratio_b = ratio_b;

    emit!(RecipeUpdated {
        admin: ctx.accounts.admin.key(),
        ratio_a,
        ratio_b,
    });
    Ok(())
}

pub fn set_fee_bps(ctx: Context<UpdateConfig>, fee_bps: u16) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(fee_bps <= MAX_FEE_BPS, BasketError::InvalidFeeBps);

    let old = config.fee_bps;
    config.fee_bps = fee_bps;

    emit!(FeeBpsUpdated {
        admin: ctx.accounts.admin.key(),
        old_fee_bps: old,
        new_fee_bps: fee_bps,
    });
    Ok(())
}

pub fn set_fee_recipient(ctx: Context<UpdateConfig>, fee_recipient: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(fee_recipient != Pubkey::default(), BasketError::InvalidFeeRecipient);

    let old = config.fee_recipient;
    config.fee_recipient = fee_recipient;

    emit!(FeeRecipientUpdated {
        admin: ctx.accounts.admin.key(),
        old_recipient: old,
        new_recipient: fee_recipient,
    });
    Ok(())
}

pub fn set_admin(ctx: Context<UpdateConfig>, new_admin: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(new_admin != Pubkey::default(), BasketError::InvalidAdmin);

    let old = config.admin;
    config.admin = new_admin;

    emit!(AdminTransferred {
        old_admin: old,
        new_admin,
    });
    Ok(())
}

pub fn pause(ctx: Context<UpdateConfig>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(!config.paused, BasketError::AlreadyPaused);
    config.paused = true;

    emit!(PauseToggled {
        admin: ctx.accounts.admin.key(),
        paused: true,
    });
    Ok(())
}

pub fn unpause(ctx: Context<UpdateConfig>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require_admin(config, &ctx.accounts.admin)?;
    require!(config.paused, BasketError::NotPaused);
    config.paused = false;

    emit!(PauseToggled {
        admin: ctx.accounts.admin.key(),
        paused: false,
    });
    Ok(())
}
