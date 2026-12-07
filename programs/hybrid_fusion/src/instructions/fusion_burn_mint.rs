//! `fusion_burn_mint`: core action.
//!
//! Flow:
//! 1. Validate config (not paused), mints, and account ownership.
//! 2. CPI `burn` the user's input tokens (user is the burn authority).
//! 3. Convert input to output with checked u128 arithmetic:
//!    `gross_output = input * ratio_numerator / ratio_denominator`
//!    `fee          = gross_output * fee_bps / 10_000`
//!    `user_output  = gross_output - fee`
//! 4. CPI `mint_to` (signed by the mint-authority PDA) the user share and the
//!    fee share.
//! 5. Update aggregate config totals and the per-user statistics PDA.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_pack::Pack;
use anchor_spl::token::{burn, mint_to, Burn, MintTo, Token};
use anchor_spl::token::spl_token::{
    self,
    state::{Account as SplTokenAccount, Mint as SplMint},
};

use crate::constants::*;
use crate::error::HybridFusionError;
use crate::error::HybridFusionError::*;
use crate::events::*;
use crate::state::{FusionConfig, UserFusionState};

// NOTE: SPL mints/ATAs below use `UncheckedAccount` plus manual validation.
// The heavy `Account<'info, Mint>/TokenAccount>` wrappers pushed the derived
// `try_accounts` frame past the 4096-byte SBF stack limit (runtime access
// violation), so they are unpacked by hand in the handler instead.

#[derive(Accounts)]
pub struct FusionBurnMint<'info> {
    /// User signing the transaction; pays for the user-state account on first use.
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CONFIG],
        bump = config.bump,
    )]
    pub config: Account<'info, FusionConfig>,

    /// Per-user statistics PDA, created on first fusion.
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + UserFusionState::INIT_SPACE,
        seeds = [SEED_USER_FUSION, config.key().as_ref(), user.key().as_ref()],
        bump,
    )]
    pub user_state: Account<'info, UserFusionState>,

    /// CHECK: Validated in the handler: key == config.input_mint, owner == SPL token
    /// program, and unpacked as an SPL mint; replaced with UncheckedAccount to keep
    /// the derived try_accounts frame under the 4096-byte SBF stack limit.
    #[account(mut)]
    pub input_mint: UncheckedAccount<'info>,
    /// CHECK: Validated in the handler: key == config.output_mint, owner == SPL token
    /// program, and mint_authority == the mint-authority PDA.
    #[account(mut)]
    pub output_mint: UncheckedAccount<'info>,

    /// CHECK: Validated in the handler: SPL token account, mint == config.input_mint,
    /// owner == user; user is the burn authority for the CPI.
    #[account(mut)]
    pub user_input_ata: UncheckedAccount<'info>,

    /// CHECK: Validated in the handler: SPL token account, mint == config.output_mint,
    /// owner == user; receives the user share of output tokens.
    #[account(mut)]
    pub user_output_ata: UncheckedAccount<'info>,

    /// CHECK: Validated in the handler: SPL token account, mint == config.output_mint,
    /// owner == config.fee_recipient; receives the protocol fee.
    #[account(mut)]
    pub fee_recipient_ata: UncheckedAccount<'info>,

    /// CHECK: PDA that holds output-mint authority; signs the mint_to CPIs.
    #[account(
        seeds = [SEED_MINT_AUTHORITY],
        bump = config.mint_authority_bump,
    )]
    pub mint_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<FusionBurnMint>, input_amount: u64) -> Result<()> {
    let config = &ctx.accounts.config;

    // ---- Guards ---------------------------------------------------------------
    require!(!config.paused, HybridFusionError::ProtocolPaused);
    require!(input_amount > 0, HybridFusionError::ZeroAmount);
    require_eq!(
        ctx.accounts.input_mint.key(),
        config.input_mint,
        HybridFusionError::MintMismatch
    );
    require_eq!(
        ctx.accounts.output_mint.key(),
        config.output_mint,
        HybridFusionError::MintMismatch
    );

    // ---- Manual SPL account validation (replaces heavy Account wrappers) ----
    let token_program_id = spl_token::ID;
    require_keys_eq!(
        *ctx.accounts.input_mint.owner,
        token_program_id,
        HybridFusionError::MintMismatch
    );
    require_keys_eq!(
        *ctx.accounts.output_mint.owner,
        token_program_id,
        HybridFusionError::MintMismatch
    );

    let output_mint_state = SplMint::unpack(&ctx.accounts.output_mint.try_borrow_data()?)
        .map_err(|_| HybridFusionError::InvalidMintAuthority)?;
    require!(
        output_mint_state.mint_authority.as_ref() == Some(&ctx.accounts.mint_authority.key()).into(),
        HybridFusionError::InvalidMintAuthority
    );

    let input_ata = SplTokenAccount::unpack(&ctx.accounts.user_input_ata.try_borrow_data()?)
        .map_err(|_| HybridFusionError::MintMismatch)?;
    require_keys_eq!(input_ata.mint, config.input_mint.key(), HybridFusionError::MintMismatch);
    require_keys_eq!(
        input_ata.owner,
        ctx.accounts.user.key(),
        HybridFusionError::UnauthorizedAdmin
    );

    let user_ata = SplTokenAccount::unpack(&ctx.accounts.user_output_ata.try_borrow_data()?)
        .map_err(|_| HybridFusionError::MintMismatch)?;
    require_keys_eq!(user_ata.mint, config.output_mint.key(), HybridFusionError::MintMismatch);
    require_keys_eq!(
        user_ata.owner,
        ctx.accounts.user.key(),
        HybridFusionError::UnauthorizedAdmin
    );

    let fee_ata = SplTokenAccount::unpack(&ctx.accounts.fee_recipient_ata.try_borrow_data()?)
        .map_err(|_| HybridFusionError::MintMismatch)?;
    require_keys_eq!(fee_ata.mint, config.output_mint.key(), HybridFusionError::MintMismatch);
    require_keys_eq!(
        fee_ata.owner,
        config.fee_recipient.key(),
        HybridFusionError::UnauthorizedAdmin
    );

    // Validate (and initialize on first use) the user statistics PDA.
    let user_state = &mut ctx.accounts.user_state;
    if user_state.fusion_count > 0 {
        require_keys_eq!(user_state.owner, ctx.accounts.user.key(), HybridFusionError::UserStateMismatch);
        require_keys_eq!(user_state.config, config.key(), HybridFusionError::UserStateMismatch);
    } else {
        user_state.owner = ctx.accounts.user.key();
        user_state.config = config.key();
    }

    // ---- 1. Burn input tokens (user signs as burn authority) -----------------
    burn(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Burn {
                mint: ctx.accounts.input_mint.to_account_info(),
                from: ctx.accounts.user_input_ata.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        input_amount,
    )?;

    // ---- 2. Checked conversion ------------------------------------------------
    let input_u128 = input_amount as u128;
    let gross_output = input_u128
        .checked_mul(config.ratio_numerator as u128)
        .and_then(|v| v.checked_div(config.ratio_denominator as u128))
        .ok_or(ArithmeticOverflow)?;
    let fee_amount = gross_output
        .checked_mul(config.fee_bps as u128)
        .and_then(|v| v.checked_div(BPS_DENOMINATOR))
        .ok_or(ArithmeticOverflow)?;
    let user_output = gross_output.checked_sub(fee_amount).ok_or(ArithmeticOverflow)?;

    require!(gross_output > 0, HybridFusionError::ZeroOutput);
    require!(gross_output <= u64::MAX as u128, HybridFusionError::AmountOverflow);
    require!(user_output <= u64::MAX as u128, HybridFusionError::AmountOverflow);
    require!(fee_amount <= u64::MAX as u128, HybridFusionError::AmountOverflow);

    // ---- 3. Mint output tokens (PDA-signed) ------------------------------------
    let signer_seeds: &[&[u8]] = &[SEED_MINT_AUTHORITY, &[config.mint_authority_bump]];
    let signer_seeds: &[&[&[u8]]] = &[signer_seeds];

    if user_output > 0 {
        mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.output_mint.to_account_info(),
                    to: ctx.accounts.user_output_ata.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
                signer_seeds,
            ),
            user_output as u64,
        )?;
    }
    if fee_amount > 0 {
        mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.output_mint.to_account_info(),
                    to: ctx.accounts.fee_recipient_ata.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
                signer_seeds,
            ),
            fee_amount as u64,
        )?;
    }

    // ---- 4. Persist totals -----------------------------------------------------
    let config = &mut ctx.accounts.config;
    config.total_fused_input = config
        .total_fused_input
        .checked_add(input_u128)
        .ok_or(ArithmeticOverflow)?;
    config.total_minted_output = config
        .total_minted_output
        .checked_add(gross_output)
        .ok_or(ArithmeticOverflow)?;
    config.total_fees_minted = config
        .total_fees_minted
        .checked_add(fee_amount)
        .ok_or(ArithmeticOverflow)?;

    user_state.total_input_fused = user_state
        .total_input_fused
        .checked_add(input_u128)
        .ok_or(ArithmeticOverflow)?;
    user_state.total_output_minted = user_state
        .total_output_minted
        .checked_add(user_output)
        .ok_or(ArithmeticOverflow)?;
    user_state.total_fees_paid = user_state
        .total_fees_paid
        .checked_add(fee_amount)
        .ok_or(ArithmeticOverflow)?;
    user_state.fusion_count = user_state
        .fusion_count
        .checked_add(1)
        .ok_or(ArithmeticOverflow)?;
    user_state.last_fusion_timestamp = Clock::get()?.unix_timestamp;

    emit!(FusionExecuted {
        user: ctx.accounts.user.key(),
        input_mint: config.input_mint,
        output_mint: config.output_mint,
        input_amount,
        gross_output: gross_output as u64,
        user_output: user_output as u64,
        fee_amount: fee_amount as u64,
        timestamp: user_state.last_fusion_timestamp,
    });

    Ok(())
}
