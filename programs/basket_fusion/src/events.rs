//! On-chain events for off-chain indexers and explorers.

use anchor_lang::prelude::*;

/// Emitted once when the config PDA is initialized.
#[event]
pub struct BasketInitialized {
    pub admin: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub basket_mint: Pubkey,
    pub ratio_a: u64,
    pub ratio_b: u64,
    pub fee_bps: u16,
    pub fee_recipient: Pubkey,
}

/// Emitted on every deposit: A and B move into the vault; basket tokens minted.
#[event]
pub struct Deposited {
    pub user: Pubkey,
    pub basket_amount: u64,
    pub deposit_a: u64,
    pub deposit_b: u64,
    pub user_basket: u64,
    pub fee_basket: u64,
    pub timestamp: i64,
}

/// Emitted on every redemption: basket burned; A and B released from vault.
#[event]
pub struct Redeemed {
    pub user: Pubkey,
    pub basket_amount: u64,
    pub withdraw_a: u64,
    pub withdraw_b: u64,
    pub timestamp: i64,
}

/// Emitted when the admin changes the recipe (only at zero supply).
#[event]
pub struct RecipeUpdated {
    pub admin: Pubkey,
    pub ratio_a: u64,
    pub ratio_b: u64,
}

/// Emitted when the admin changes the fee basis points.
#[event]
pub struct FeeBpsUpdated {
    pub admin: Pubkey,
    pub old_fee_bps: u16,
    pub new_fee_bps: u16,
}

/// Emitted when the admin changes the fee recipient.
#[event]
pub struct FeeRecipientUpdated {
    pub admin: Pubkey,
    pub old_recipient: Pubkey,
    pub new_recipient: Pubkey,
}

/// Emitted when the admin role transfers.
#[event]
pub struct AdminTransferred {
    pub old_admin: Pubkey,
    pub new_admin: Pubkey,
}

/// Emitted on pause / unpause.
#[event]
pub struct PauseToggled {
    pub admin: Pubkey,
    pub paused: bool,
}
