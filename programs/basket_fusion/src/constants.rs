//! On-chain constants: PDA seeds and protocol-wide limits.

/// Seed for the global `BasketConfig` PDA (single instance per program).
pub const SEED_CONFIG: &[u8] = b"basket_config";

/// Seed for the PDA that holds the basket mint's mint authority.
pub const SEED_MINT_AUTHORITY: &[u8] = b"basket_mint_authority";

/// Seed for the PDA that controls the two reserve vault ATAs.
pub const SEED_VAULT_AUTHORITY: &[u8] = b"basket_vault_authority";

/// Fee denominator: 10_000 basis points = 100%.
pub const BPS_DENOMINATOR: u128 = 10_000;

/// Maximum allowed protocol fee: 10_000 bps = 100%.
pub const MAX_FEE_BPS: u16 = 10_000;

/// Basket token scaling: all recipe ratios are expressed in raw (lowest
/// denomination) units per one basket token unit (`10^9`, matching the
/// assumed 9 decimals of the basket mint).
pub const BASKET_SCALE: u128 = 1_000_000_000;
