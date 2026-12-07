//! `deposit`: transfer A and B into the vault at the fixed recipe and mint the
//! basket token C; the protocol fee (in C) goes to the fee recipient ATA.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_pack::Pack;
use anchor_spl::token::{mint_to, transfer, MintTo, Token, Transfer};
use anchor_spl::token::spl_token::state::Mint as SplMint;

use crate::constants::*;
use crate::error::BasketError;
use crate::events::*;
use crate::instructions::account_checks::unpack_ata;
use crate::state::BasketConfig;

#[derive(Accounts)]
pub struct Deposit<'info> {
    /// Depositing user; signs the incoming reserve transfers and pays any
    /// account fees.
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CONFIG],
        bump = config.bump,
    )]
    pub config: Account<'info, BasketConfig>,

    /// CHECK: key must equal `config.mint_a`; owner must be the token program.
    pub mint_a: UncheckedAccount<'info>,
    /// CHECK: key must equal `config.mint_b`; owner must be the token program.
    pub mint_b: UncheckedAccount<'info>,
    /// CHECK: basket mint; authority must equal the mint-authority PDA.
    #[account(mut)]
    pub basket_mint: UncheckedAccount<'info>,

    /// CHECK: PDA that signs basket `mint_to` CPIs.
    #[account(seeds = [SEED_MINT_AUTHORITY], bump = config.mint_authority_bump)]
    pub mint_authority: UncheckedAccount<'info>,

    /// CHECK: PDA that owns the two reserve vault ATAs.
    #[account(seeds = [SEED_VAULT_AUTHORITY], bump = config.vault_authority_bump)]
    pub vault_authority: UncheckedAccount<'info>,

    /// CHECK: reserve A vault; validated as A-token account owned by the PDA.
    #[account(mut)]
    pub vault_a: UncheckedAccount<'info>,
    /// CHECK: reserve B vault; validated as B-token account owned by the PDA.
    #[account(mut)]
    pub vault_b: UncheckedAccount<'info>,

    /// CHECK: user source A ATA; validated mint/owner in the handler.
    #[account(mut)]
    pub user_a_ata: UncheckedAccount<'info>,
    /// CHECK: user source B ATA; validated mint/owner in the handler.
    #[account(mut)]
    pub user_b_ata: UncheckedAccount<'info>,
    /// CHECK: user basket destination ATA; validated mint/owner.
    #[account(mut)]
    pub user_basket_ata: UncheckedAccount<'info>,
    /// CHECK: fee recipient basket ATA; validated mint/owner.
    #[account(mut)]
    pub fee_basket_ata: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Deposit>, basket_amount: u64) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.paused, BasketError::ProtocolPaused);
    require!(basket_amount > 0, BasketError::ZeroAmount);

    // ---- Recipe math: required reserve units for the requested C amount ------
    let c = basket_amount as u128;
    let deposit_a = c
        .checked_mul(config.ratio_a as u128)
        .and_then(|v| v.checked_div(BASKET_SCALE))
        .ok_or(BasketError::ArithmeticOverflow)?;
    let deposit_b = c
        .checked_mul(config.ratio_b as u128)
        .and_then(|v| v.checked_div(BASKET_SCALE))
        .ok_or(BasketError::ArithmeticOverflow)?;
    require!(deposit_a > 0 && deposit_b > 0, BasketError::ZeroOutput);

    let fee_c = c
        .checked_mul(config.fee_bps as u128)
        .and_then(|v| v.checked_div(BPS_DENOMINATOR))
        .ok_or(BasketError::ArithmeticOverflow)?;
    let user_c = c.checked_sub(fee_c).ok_or(BasketError::ArithmeticOverflow)?;

    require!(deposit_a <= u64::MAX as u128, BasketError::AmountOverflow);
    require!(deposit_b <= u64::MAX as u128, BasketError::AmountOverflow);
    require!(fee_c <= u64::MAX as u128, BasketError::AmountOverflow);
    require!(user_c <= u64::MAX as u128, BasketError::AmountOverflow);

    // ---- Validate mints and ATAs --------------------------------------------
    require_keys_eq!(ctx.accounts.mint_a.key(), config.mint_a, BasketError::MintMismatch);
    require_keys_eq!(ctx.accounts.mint_b.key(), config.mint_b, BasketError::MintMismatch);
    require_keys_eq!(ctx.accounts.basket_mint.key(), config.basket_mint, BasketError::MintMismatch);

    let basket_mint_state = SplMint::unpack(&ctx.accounts.basket_mint.try_borrow_data()?)
        .map_err(|_| BasketError::MintMismatch)?;
    require!(
        basket_mint_state.mint_authority.as_ref() == Some(&ctx.accounts.mint_authority.key()).into(),
        BasketError::InvalidMintAuthority
    );

    let user_key = ctx.accounts.user.key();
    let vault_key = ctx.accounts.vault_authority.key();

    let user_a = unpack_ata(&ctx.accounts.user_a_ata, &config.mint_a, &user_key)?;
    let user_b = unpack_ata(&ctx.accounts.user_b_ata, &config.mint_b, &user_key)?;
    let _vault_a = unpack_ata(&ctx.accounts.vault_a, &config.mint_a, &vault_key)?;
    let _vault_b = unpack_ata(&ctx.accounts.vault_b, &config.mint_b, &vault_key)?;
    let _user_c = unpack_ata(&ctx.accounts.user_basket_ata, &config.basket_mint, &user_key)?;
    let _fee_c = unpack_ata(&ctx.accounts.fee_basket_ata, &config.basket_mint, &config.fee_recipient)?;

    require!(user_a.amount >= deposit_a as u64, BasketError::InsufficientUserBalance);
    require!(user_b.amount >= deposit_b as u64, BasketError::InsufficientUserBalance);

    let token_program = ctx.accounts.token_program.to_account_info();

    // ---- 1. Transfer reserves from user into the vault PDA ------------------
    transfer(
        CpiContext::new(
            token_program.clone(),
            Transfer {
                from: ctx.accounts.user_a_ata.to_account_info(),
                to: ctx.accounts.vault_a.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        deposit_a as u64,
    )?;
    transfer(
        CpiContext::new(
            token_program.clone(),
            Transfer {
                from: ctx.accounts.user_b_ata.to_account_info(),
                to: ctx.accounts.vault_b.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        deposit_b as u64,
    )?;

    // ---- 2. Mint basket tokens: user share + fee share (PDA signs) ----------
    let signer_seeds: &[&[u8]] = &[SEED_MINT_AUTHORITY, &[config.mint_authority_bump]];
    let signer_seeds: &[&[&[u8]]] = &[signer_seeds];

    if user_c > 0 {
        mint_to(
            CpiContext::new_with_signer(
                token_program.clone(),
                MintTo {
                    mint: ctx.accounts.basket_mint.to_account_info(),
                    to: ctx.accounts.user_basket_ata.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
                signer_seeds,
            ),
            user_c as u64,
        )?;
    }
    if fee_c > 0 {
        mint_to(
            CpiContext::new_with_signer(
                token_program,
                MintTo {
                    mint: ctx.accounts.basket_mint.to_account_info(),
                    to: ctx.accounts.fee_basket_ata.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
                signer_seeds,
            ),
            fee_c as u64,
        )?;
    }

    // ---- 3. Persist lifetime totals ------------------------------------------
    let config = &mut ctx.accounts.config;
    config.total_c_supply = config.total_c_supply.checked_add(c).ok_or(BasketError::ArithmeticOverflow)?;
    config.total_deposited_a = config.total_deposited_a.checked_add(deposit_a).ok_or(BasketError::ArithmeticOverflow)?;
    config.total_deposited_b = config.total_deposited_b.checked_add(deposit_b).ok_or(BasketError::ArithmeticOverflow)?;
    config.total_fees_minted = config.total_fees_minted.checked_add(fee_c).ok_or(BasketError::ArithmeticOverflow)?;
    config.deposit_count = config.deposit_count.checked_add(1).ok_or(BasketError::ArithmeticOverflow)?;

    emit!(Deposited {
        user: user_key,
        basket_amount: basket_amount,
        deposit_a: deposit_a as u64,
        deposit_b: deposit_b as u64,
        user_basket: user_c as u64,
        fee_basket: fee_c as u64,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
