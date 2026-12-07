//! Persisted account state (PDAs).

use anchor_lang::prelude::*;

/// Global protocol configuration.
///
/// PDA seeds: `[SEED_CONFIG]`. One instance per program deployment.
#[account]
#[derive(InitSpace)]
pub struct FusionConfig {
    /// Privileged admin permitted to change parameters and pause the protocol.
    pub admin: Pubkey,

    /// SPL token burned by users during fusion.
    pub input_mint: Pubkey,

    /// SPL token minted to users; its mint authority must be the
    /// mint-authority PDA (`SEED_MINT_AUTHORITY`).
    pub output_mint: Pubkey,

    /// Bump of the mint-authority PDA.
    pub mint_authority_bump: u8,

    /// Protocol fee in basis points (1 bps = 0.01%), taken in the output token.
    pub fee_bps: u16,

    /// Owner (pubkey) of the fee recipient output-token ATA.
    pub fee_recipient: Pubkey,

    /// Conversion numerator: `output = input * ratio_numerator / ratio_denominator`.
    pub ratio_numerator: u64,

    /// Conversion denominator (strictly positive).
    pub ratio_denominator: u64,

    /// Freeze switch: when `true`, `fusion_burn_mint` rejects all calls.
    pub paused: bool,

    /// Lifetime aggregate statistics (u128 to avoid precision loss).
    pub total_fused_input: u128,
    pub total_minted_output: u128,
    pub total_fees_minted: u128,

    /// Bump of this config PDA.
    pub bump: u8,
}

/// Per-user cumulative fusion statistics.
///
/// PDA seeds: `[SEED_USER_FUSION, config pubkey, owner pubkey]`.
#[account]
#[derive(InitSpace)]
pub struct UserFusionState {
    /// Owner wallet of this state (signer of fusion transactions).
    pub owner: Pubkey,

    /// Config PDA this state belongs to.
    pub config: Pubkey,

    pub total_input_fused: u128,
    pub total_output_minted: u128,
    pub total_fees_paid: u128,
    pub fusion_count: u64,
    pub last_fusion_timestamp: i64,

    pub bump: u8,
}
