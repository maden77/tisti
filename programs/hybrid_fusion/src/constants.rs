//! On-chain constants: PDA seeds and protocol-wide limits.

/// Seed for the global `FusionConfig` PDA (single instance per program).
pub const SEED_CONFIG: &[u8] = b"config";

/// Seed for the per-user `UserFusionState` PDA; additional seeds are
/// `(config pubkey, owner pubkey)`.
pub const SEED_USER_FUSION: &[u8] = b"user_fusion";

/// Seed for the PDA that holds the output mint's mint authority.
pub const SEED_MINT_AUTHORITY: &[u8] = b"mint_authority";

/// Fee denominator: 10_000 basis points = 100%.
pub const BPS_DENOMINATOR: u128 = 10_000;

/// Maximum allowed protocol fee: 10_000 bps = 100%.
pub const MAX_FEE_BPS: u16 = 10_000;

/// Default protocol fee: 50 bps = 0.50% (used as a sanity reference; the
/// actual value lives in the config account).
pub const DEFAULT_FEE_BPS: u16 = 50;
