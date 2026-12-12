//! Subscription participation and lifecycle states (SUB-*).

use super::ids::SubscriptionId;
use super::plan::Plan;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubscriptionStatus {
    Active,
    Suspended,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subscription {
    pub id: SubscriptionId,
    pub plan: Plan,
    pub status: SubscriptionStatus,
}

impl Subscription {
    pub fn activate(id: impl Into<SubscriptionId>, plan: Plan) -> Self {
        Self {
            id: id.into(),
            plan,
            status: SubscriptionStatus::Active,
        }
    }

    pub fn is_active(&self) -> bool {
        self.status == SubscriptionStatus::Active
    }

    pub fn is_suspended(&self) -> bool {
        self.status == SubscriptionStatus::Suspended
    }

    pub fn is_cancelled(&self) -> bool {
        self.status == SubscriptionStatus::Cancelled
    }

    /// Current non-cancelled subscription for D-01 / SUB-004 checks.
    pub fn is_current(&self) -> bool {
        !self.is_cancelled()
    }
}
