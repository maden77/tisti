//! On-chain events emitted for off-chain indexers and explorers.

use anchor_lang::prelude::*;

/// Emitted once when the config PDA is initialized.
#[event]
pub struct ConfigInitialized {
    pub admin: Pubkey,
    pub input_mint: Pubkey,
    pub output_mint: Pubkey,
    pub fee_bps: u16,
    pub ratio_numerator: u64,
    pub ratio_denominator: u64,
}

/// Emitted on every successful burn-to-mint fusion.
#[event]
pub struct FusionExecuted {
    pub user: Pubkey,
    pub input_mint: Pubkey,
    pub output_mint: Pubkey,
    pub input_amount: u64,
    /// Total output minted (user share + fee share).
    pub gross_output: u64,
    /// Output sent to the user.
    pub user_output: u64,
    /// Output taken as protocol fee.
    pub fee_amount: u64,
    pub timestamp: i64,
}

/// Emitted when the admin changes the conversion ratio.
#[event]
pub struct RatioUpdated {
    pub admin: Pubkey,
    pub ratio_numerator: u64,
    pub ratio_denominator: u64,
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
