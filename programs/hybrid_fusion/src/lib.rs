//! # Hybrid Fusion
//!
//! Burn-to-mint SPL token fusion protocol built on Anchor 0.30.
//!
//! Users burn the configured input SPL token; the program (via its mint-authority
//! PDA) mints the configured output token using a conversion ratio. A protocol
//! fee (basis points, taken in the output token) accrues to the fee recipient.
//!
//! Security model:
//! - Output mint authority = immutable PDA (`SEED_MINT_AUTHORITY`), the program
//!   signs `mint_to` CPIs; no external keypair can mint output tokens.
//! - Input burn authority = the user's wallet signature; the program can never
//!   burn tokens it does not own.
//! - Admin role controls parameters and a pause switch; all admin actions emit
//!   events and validate signatures/constraints.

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
pub mod hybrid_fusion {
    use super::*;

    /// One-time initialization of the global config PDA. The payer becomes admin.
    pub fn initialize(
        ctx: Context<Initialize>,
        ratio_numerator: u64,
        ratio_denominator: u64,
        fee_bps: u16,
        fee_recipient: Pubkey,
    ) -> Result<()> {
        instructions::initialize::handler(
            ctx,
            ratio_numerator,
            ratio_denominator,
            fee_bps,
            fee_recipient,
        )
    }

    /// Core action: burn `input_amount` input tokens and mint output tokens
    /// (ratio conversion; protocol fee deducted from the output amount).
    pub fn fusion_burn_mint(ctx: Context<FusionBurnMint>, input_amount: u64) -> Result<()> {
        instructions::fusion_burn_mint::handler(ctx, input_amount)
    }

    /// Admin: update the conversion ratio `output = input * numerator / denominator`.
    pub fn set_ratio(
        ctx: Context<UpdateConfig>,
        ratio_numerator: u64,
        ratio_denominator: u64,
    ) -> Result<()> {
        instructions::admin::set_ratio(ctx, ratio_numerator, ratio_denominator)
    }

    /// Admin: update the protocol fee in basis points (0..=10000).
    pub fn set_fee_bps(ctx: Context<UpdateConfig>, fee_bps: u16) -> Result<()> {
        instructions::admin::set_fee_bps(ctx, fee_bps)
    }

    /// Admin: update the fee recipient (owner of the fee ATA).
    pub fn set_fee_recipient(ctx: Context<UpdateConfig>, fee_recipient: Pubkey) -> Result<()> {
        instructions::admin::set_fee_recipient(ctx, fee_recipient)
    }

    /// Admin: transfer the admin role to a new pubkey.
    pub fn set_admin(ctx: Context<UpdateConfig>, new_admin: Pubkey) -> Result<()> {
        instructions::admin::set_admin(ctx, new_admin)
    }

    /// Admin: pause all fusion actions.
    pub fn pause(ctx: Context<UpdateConfig>) -> Result<()> {
        instructions::admin::pause(ctx)
    }

    /// Admin: resume fusion actions.
    pub fn unpause(ctx: Context<UpdateConfig>) -> Result<()> {
        instructions::admin::unpause(ctx)
    }
}
