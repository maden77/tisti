//! Manual SPL account validation for `UncheckedAccount` fields.
//!
//! Heavy `Account<'info, TokenAccount>` wrappers push the derived
//! `try_accounts` frame past the 4096-byte SBF stack limit, so token accounts
//! are unpacked by hand here.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_pack::Pack;
use anchor_spl::token::spl_token::state::Account as SplTokenAccount;

use crate::error::BasketError;

/// Unpack an SPL token account and verify its mint and owner.
pub fn unpack_ata(
    account: &AccountInfo,
    expected_mint: &Pubkey,
    expected_owner: &Pubkey,
) -> Result<SplTokenAccount> {
    let ata = SplTokenAccount::unpack(&account.try_borrow_data()?)
        .map_err(|_| BasketError::MintMismatch)?;
    require_keys_eq!(ata.mint, *expected_mint, BasketError::MintMismatch);
    require_keys_eq!(ata.owner, *expected_owner, BasketError::MintMismatch);
    Ok(ata)
}
