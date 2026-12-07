//! `redeem`: burn basket token C and release the recipe amount of A and B
//! from the vault PDA back to the user.

use anchor_lang::prelude::*;
use anchor_spl::token::{burn, transfer, Burn, Token, Transfer};

use crate::constants::*;
use crate::error::BasketError;
use crate::events::*;
use crate::instructions::account_checks::unpack_ata;
use crate::state::BasketConfig;

#[derive(Accounts)]
pub struct Redeem<'info> {
    /// Redeeming user; signs the basket burn and receives reserves.
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CONFIG],
        bump = config.bump,
    )]
    pub config: Account<'info, BasketConfig>,

    /// CHECK: key must equal `config.mint_a`.
    pub mint_a: UncheckedAccount<'info>,
    /// CHECK: key must equal `config.mint_b`.
    pub mint_b: UncheckedAccount<'info>,
    /// CHECK: basket mint being burned.
    #[account(mut)]
    pub basket_mint: UncheckedAccount<'info>,

    /// CHECK: PDA that owns and signs for the reserve vault ATAs.
    #[account(seeds = [SEED_VAULT_AUTHORITY], bump = config.vault_authority_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    /// CHECK: reserve A source vault; validated mint/owner/balance.
    #[account(mut)]
    pub vault_a: UncheckedAccount<'info>,
    /// CHECK: reserve B source vault; validated mint/owner/balance.
    #[account(mut)]
    pub vault_b: UncheckedAccount<'info>,

    /// CHECK: user basket source ATA being burned; validated mint/owner.
    #[account(mut)]
    pub user_basket_ata: UncheckedAccount<'info>,
    /// CHECK: user A destination ATA; validated mint/owner.
    #[account(mut)]
    pub user_a_ata: UncheckedAccount<'info>,
    /// CHECK: user B destination ATA; validated mint/owner.
    #[account(mut)]
    pub user_b_ata: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Redeem>, basket_amount: u64) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.paused, BasketError::ProtocolPaused);
    require!(basket_amount > 0, BasketError::ZeroAmount);

    // ---- Recipe math: reserves released for the burned C amount -------------
    let c = basket_amount as u128;
    let out_a = c
        .checked_mul(config.ratio_a as u128)
        .and_then(|v| v.checked_div(BASKET_SCALE))
        .ok_or(BasketError::ArithmeticOverflow)?;
    let out_b = c
        .checked_mul(config.ratio_b as u128)
        .and_then(|v| v.checked_div(BASKET_SCALE))
        .ok_or(BasketError::ArithmeticOverflow)?;
    require!(out_a > 0 && out_b > 0, BasketError::ZeroOutput);
    require!(out_a <= u64::MAX as u128, BasketError::AmountOverflow);
    require!(out_b <= u64::MAX as u128, BasketError::AmountOverflow);

    require_keys_eq!(ctx.accounts.mint_a.key(), config.mint_a, BasketError::MintMismatch);
    require_keys_eq!(ctx.accounts.mint_b.key(), config.mint_b, BasketError::MintMismatch);
    require_keys_eq!(ctx.accounts.basket_mint.key(), config.basket_mint, BasketError::MintMismatch);

    let user_key = ctx.accounts.user.key();
    let vault_key = ctx.accounts.vault_authority.key();

    let vault_a = unpack_ata(&ctx.accounts.vault_a, &config.mint_a, &vault_key)?;
    let vault_b = unpack_ata(&ctx.accounts.vault_b, &config.mint_b, &vault_key)?;
    let _user_c = unpack_ata(&ctx.accounts.user_basket_ata, &config.basket_mint, &user_key)?;
    let _user_a = unpack_ata(&ctx.accounts.user_a_ata, &config.mint_a, &user_key)?;
    let _user_b = unpack_ata(&ctx.accounts.user_b_ata, &config.mint_b, &user_key)?;

    require!(vault_a.amount >= out_a as u64, BasketError::VaultInsufficient);
    require!(vault_b.amount >= out_b as u64, BasketError::VaultInsufficient);

    // ---- 1. Burn basket tokens held by the user -----------------------------
    burn(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Burn {
                mint: ctx.accounts.basket_mint.to_account_info(),
                from: ctx.accounts.user_basket_ata.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        basket_amount,
    )?;

    // ---- 2. Release reserves from the vault PDA ------------------------------
    let signer_seeds: &[&[u8]] = &[SEED_VAULT_AUTHORITY, &[config.vault_authority_bump]];
    let signer_seeds: &[&[&[u8]]] = &[signer_seeds];
    let token_program = ctx.accounts.token_program.to_account_info();

    transfer(
        CpiContext::new_with_signer(
            token_program.clone(),
            Transfer {
                from: ctx.accounts.vault_a.to_account_info(),
                to: ctx.accounts.user_a_ata.to_account_info(),
                authority: ctx.accounts.vault_authority.to_account_info(),
            },
            signer_seeds,
        ),
        out_a as u64,
    )?;
    transfer(
        CpiContext::new_with_signer(
            token_program,
            Transfer {
                from: ctx.accounts.vault_b.to_account_info(),
                to: ctx.accounts.user_b_ata.to_account_info(),
                authority: ctx.accounts.vault_authority.to_account_info(),
            },
            signer_seeds,
        ),
        out_b as u64,
    )?;

    // ---- 3. Persist lifetime totals --------------------------------------------
    let config = &mut ctx.accounts.config;
    config.total_c_supply = config.total_c_supply.checked_sub(c).ok_or(BasketError::ArithmeticOverflow)?;
    config.total_deposited_a = config.total_deposited_a.checked_sub(out_a).ok_or(BasketError::ArithmeticOverflow)?;
    config.total_deposited_b = config.total_deposited_b.checked_sub(out_b).ok_or(BasketError::ArithmeticOverflow)?;
    config.redeem_count = config.redeem_count.checked_add(1).ok_or(BasketError::ArithmeticOverflow)?;

    emit!(Redeemed {
        user: user_key,
        basket_amount,
        withdraw_a: out_a as u64,
        withdraw_b: out_b as u64,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
