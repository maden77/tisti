//! Custom program errors for the basket vault.

use anchor_lang::prelude::*;

#[error_code]
pub enum BasketError {
    /// The admin has paused deposit/redeem.
    #[msg("Protocol is paused by the admin")]
    ProtocolPaused,

    /// Signer is not the configured admin.
    #[msg("Unauthorized: admin signature required for this instruction")]
    UnauthorizedAdmin,

    /// Fee bps outside [0, 10000].
    #[msg("Fee basis points must be between 0 and 10000")]
    InvalidFeeBps,

    /// Recipe ratios must both be positive.
    #[msg("Recipe ratios must both be greater than zero")]
    InvalidRatio,

    /// Passed mint differs from a configured mint.
    #[msg("Token mint does not match the configured basket mints")]
    MintMismatch,

    /// Basket mint authority must be the mint-authority PDA.
    #[msg("Basket mint authority must equal the program mint-authority PDA")]
    InvalidMintAuthority,

    /// Checked arithmetic failed (overflow, underflow, division by zero).
    #[msg("Arithmetic overflow, underflow, or division by zero")]
    ArithmeticOverflow,

    /// User submitted a zero amount.
    #[msg("Amount must be greater than zero")]
    ZeroAmount,

    /// Conversion yields zero tokens for the requested amount.
    #[msg("Computed token amount is zero")]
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

    /// Computed token amount exceeds the SPL u64 supply precision.
    #[msg("Computed token amount exceeds u64 supply precision")]
    AmountOverflow,

    /// The two reserve mints must be distinct and distinct from the basket mint.
    #[msg("Mints must be pairwise distinct")]
    SameMint,

    /// A reserve vault does not hold enough tokens for this redemption.
    #[msg("Reserve vault balance is insufficient for redemption")]
    VaultInsufficient,

    /// User source ATA balance is smaller than the required recipe amount.
    #[msg("User token balance is insufficient for the required recipe amount")]
    InsufficientUserBalance,

    /// Recipe can only be changed while supply is zero (and protocol paused).
    #[msg("Cannot change the recipe while basket supply or reserves are non-zero")]
    SupplyNonZero,
}
