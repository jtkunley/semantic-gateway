//! Account access state and simulated verification (ACC-*).

use super::ids::AccountId;
use super::profile::Profile;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccountStatus {
    Active,
    Locked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: AccountId,
    pub status: AccountStatus,
    pub profile: Profile,
    /// Established by scenario / supporting activity — never by customer assertion (ACC-002, D-07).
    pub identity_verified: bool,
}

impl Account {
    pub fn new(id: impl Into<AccountId>, profile: Profile) -> Self {
        Self {
            id: id.into(),
            status: AccountStatus::Active,
            profile,
            identity_verified: false,
        }
    }

    pub fn is_active(&self) -> bool {
        self.status == AccountStatus::Active
    }

    pub fn is_locked(&self) -> bool {
        self.status == AccountStatus::Locked
    }

    pub fn can_restore(&self) -> bool {
        self.is_locked() && self.identity_verified
    }
}
