//! Custom program errors.

use anchor_lang::prelude::*;

#[error_code]
pub enum HybridFusionError {
    /// The admin has paused the protocol; fusion actions are rejected.
    #[msg("Protocol is paused by the admin")]
    ProtocolPaused,

    /// Signer is not the configured admin.
    #[msg("Unauthorized: admin signature required for this instruction")]
    UnauthorizedAdmin,

    /// Fee bps outside [0, 10000].
    #[msg("Fee basis points must be between 0 and 10000")]
    InvalidFeeBps,

    /// Ratio numerator/denominator must both be positive.
    #[msg("Ratio numerator and denominator must both be greater than zero")]
    InvalidRatio,

    /// Passed mint differs from the configured protocol mints.
    #[msg("Token mint does not match the configured protocol mints")]
    MintMismatch,

    /// Output mint must be controlled by the mint-authority PDA.
    #[msg("Output mint authority must equal the program mint-authority PDA")]
    InvalidMintAuthority,

    /// Checked arithmetic failed (overflow, underflow, division by zero).
    #[msg("Arithmetic overflow, underflow, or division by zero")]
    ArithmeticOverflow,

    /// User submitted a zero amount.
    #[msg("Input amount must be greater than zero")]
    ZeroAmount,

    /// Conversion yields zero output.
    #[msg("Computed output amount is zero for this input")]
    ZeroOutput,

    /// Fee recipient cannot be the default (zero) pubkey.
    #[msg("Fee recipient pubkey cannot be default/zero")]
    InvalidFeeRecipient,

    /// New admin cannot be the default (zero) pubkey.
    #[msg("New admin pubkey cannot be default/zero")]
    InvalidAdmin,

    /// Pause called while already paused.
    #[msg("Protocol is already paused")]
    AlreadyPaused,

    /// Unpause called while not paused.
    #[msg("Protocol is not paused")]
    NotPaused,

    /// Output/fee amount cannot be represented in the SPL token u64 amount.
    #[msg("Computed token amount exceeds u64 supply precision")]
    AmountOverflow,

    /// Existing user state belongs to another config or owner.
    #[msg("User state belongs to a different config or owner")]
    UserStateMismatch,

    /// Input and output mints must be distinct.
    #[msg("Input and output mint must be different")]
    SameMint,
}
