//! # Basket Fusion (Model B — fixed-ratio vault)
//!
//! Two reserve meme tokens (A and B) are held in program-controlled vaults.
//! Depositing A + B in the fixed recipe mints the basket receipt token C;
//! redeeming burns C and releases the matching recipe amount of A and B.
//!
//! Security model:
//! - Basket mint authority = immutable PDA (`SEED_MINT_AUTHORITY`); the
//!   program signs every `mint_to` CPI, no external keypair can mint C.
//! - Vault authority = separate PDA (`SEED_VAULT_AUTHORITY`) that signs
//!   outbound reserve transfers; users never hold vault withdrawal authority.
//! - Incoming deposit transfers are signed by the user; outbound redemption
//!   transfers are signed by the vault PDA after C is burned.
//! - Admin controls recipe (only at zero supply), fee bps, recipient, and a
//!   pause switch; all admin actions validate `config.admin` and emit events.

use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

// Placeholder valid (system program ID). `anchor keys sync` menggantikan ini
// dengan keypair asli hasil `anchor build`.
declare_id!("11111111111111111111111111111111");

#[program]
pub mod basket_fusion {
    use super::*;

    /// One-time setup of the config PDA and recipe.
    pub fn initialize(
        ctx: Context<Initialize>,
        ratio_a: u64,
        ratio_b: u64,
        fee_bps: u16,
        fee_recipient: Pubkey,
    ) -> Result<()> {
        instructions::initialize::handler(ctx, ratio_a, ratio_b, fee_bps, fee_recipient)
    }

    /// Deposit the recipe amount of A and B; mint basket token C (fee in C).
    pub fn deposit(ctx: Context<Deposit>, basket_amount: u64) -> Result<()> {
        instructions::deposit::handler(ctx, basket_amount)
    }

    /// Burn basket token C and withdraw the recipe amount of A and B.
    pub fn redeem(ctx: Context<Redeem>, basket_amount: u64) -> Result<()> {
        instructions::redeem::handler(ctx, basket_amount)
    }

    /// Admin: update the recipe (allowed only at zero supply).
    pub fn set_recipe(ctx: Context<UpdateConfig>, ratio_a: u64, ratio_b: u64) -> Result<()> {
        instructions::admin::set_recipe(ctx, ratio_a, ratio_b)
    }

    /// Admin: update the protocol fee in basis points (0..=10000).
    pub fn set_fee_bps(ctx: Context<UpdateConfig>, fee_bps: u16) -> Result<()> {
        instructions::admin::set_fee_bps(ctx, fee_bps)
    }

    /// Admin: update the fee recipient (owner of the fee basket ATA).
    pub fn set_fee_recipient(ctx: Context<UpdateConfig>, fee_recipient: Pubkey) -> Result<()> {
        instructions::admin::set_fee_recipient(ctx, fee_recipient)
    }

    /// Admin: transfer the admin role to a new pubkey.
    pub fn set_admin(ctx: Context<UpdateConfig>, new_admin: Pubkey) -> Result<()> {
        instructions::admin::set_admin(ctx, new_admin)
    }

    /// Admin: pause deposit and redeem.
    pub fn pause(ctx: Context<UpdateConfig>) -> Result<()> {
        instructions::admin::pause(ctx)
    }

    /// Admin: resume deposit and redeem.
    pub fn unpause(ctx: Context<UpdateConfig>) -> Result<()> {
        instructions::admin::unpause(ctx)
    }
}
