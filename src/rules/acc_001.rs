//! ACC-001 — Locked account may not update profile (among other mutations).

use crate::domain::{Account, Outcome};

/// Profile update is blocked while the account is Locked.
pub fn reject_profile_update_if_locked(account: &Account) -> Option<Outcome> {
    if account.is_locked() {
        Some(Outcome::rejected(
            &["ACC-001"],
            "account is locked; profile updates are not permitted",
        ))
    } else {
        None
    }
}
