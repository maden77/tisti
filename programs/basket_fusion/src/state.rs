//! Persisted account state for the basket vault (PDA).

use anchor_lang::prelude::*;

/// Global basket configuration and lifetime reserves accounting.
///
/// PDA seeds: `[SEED_CONFIG]`. One instance per program deployment.
#[account]
#[derive(InitSpace)]
pub struct BasketConfig {
    /// Privileged admin permitted to change parameters and pause the protocol.
    pub admin: Pubkey,

    /// Reserve token A (users transfer this into the vault on deposit).
    pub mint_a: Pubkey,

    /// Reserve token B.
    pub mint_b: Pubkey,

    /// Basket receipt token minted on deposit and burned on redemption.
    pub basket_mint: Pubkey,

    /// Bump of the mint-authority PDA (signs `mint_to` for the basket mint).
    pub mint_authority_bump: u8,

    /// Bump of the vault-authority PDA (signs transfers out of the reserves).
    pub vault_authority_bump: u8,

    /// Owner (pubkey) of the fee-recipient basket-token ATA.
    pub fee_recipient: Pubkey,

    /// Recipe: raw units of A per one basket token unit (scaled by
    /// `BASKET_SCALE`). Example `10^9` = 1 whole A (9 decimals) per basket.
    pub ratio_a: u64,

    /// Raw units of B per one basket token unit (scaled by `BASKET_SCALE`).
    pub ratio_b: u64,

    /// Protocol fee in basis points, taken from the minted basket amount.
    pub fee_bps: u16,

    /// Freeze switch: when `true`, deposit and redeem are rejected.
    pub paused: bool,

    /// Total outstanding basket supply (gross, including fees).
    pub total_c_supply: u128,

    /// Lifetime aggregate units held/historically deposited of A and B.
    pub total_deposited_a: u128,
    pub total_deposited_b: u128,

    /// Lifetime basket tokens paid as protocol fees.
    pub total_fees_minted: u128,

    pub deposit_count: u64,
    pub redeem_count: u64,

    /// Bump of this config PDA.
    pub bump: u8,
}
