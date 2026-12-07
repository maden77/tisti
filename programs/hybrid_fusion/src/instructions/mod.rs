//! Instruction handlers.

pub mod admin;
pub mod fusion_burn_mint;
pub mod initialize;

// Both `fusion_burn_mint` and `initialize` export a `handler` fn; the program
// macro consumes the account structs through these globs, so keep them and
// silence the benign ambiguous-reexport lint.
#[allow(ambiguous_glob_reexports)]
pub use admin::*;
#[allow(ambiguous_glob_reexports)]
pub use fusion_burn_mint::*;
#[allow(ambiguous_glob_reexports)]
pub use initialize::*;
