//! Instruction handlers for the basket vault.

pub mod account_checks;
pub mod admin;
pub mod deposit;
pub mod initialize;
pub mod redeem;

// Both handlers export a `handler` fn; the program macro consumes the account
// structs through these globs, so keep them and silence the benign lint.
#[allow(ambiguous_glob_reexports)]
pub use admin::*;
#[allow(ambiguous_glob_reexports)]
pub use deposit::*;
#[allow(ambiguous_glob_reexports)]
pub use initialize::*;
#[allow(ambiguous_glob_reexports)]
pub use redeem::*;
