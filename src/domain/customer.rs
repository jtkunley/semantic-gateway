//! Customer aggregate — scope boundary for GEN-002.

use super::account::Account;
use super::activity::BusinessActivity;
use super::charge::Charge;
use super::dispute::Dispute;
use super::ids::CustomerId;
use super::refund_request::RefundRequest;
use super::subscription::{Subscription, SubscriptionStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Customer {
    pub id: CustomerId,
    pub account: Account,
    pub subscriptions: Vec<Subscription>,
    pub charges: Vec<Charge>,
    pub refund_requests: Vec<RefundRequest>,
    pub disputes: Vec<Dispute>,
    pub activities: Vec<BusinessActivity>,
}

impl Customer {
    pub fn new(id: impl Into<CustomerId>, account: Account) -> Self {
        Self {
            id: id.into(),
            account,
            subscriptions: Vec::new(),
            charges: Vec::new(),
            refund_requests: Vec::new(),
            disputes: Vec::new(),
            activities: Vec::new(),
        }
    }

    /// At most one current non-cancelled subscription (D-01).
    pub fn current_subscription(&self) -> Option<&Subscription> {
        self.subscriptions.iter().find(|s| s.is_current())
    }

    pub fn current_subscription_mut(&mut self) -> Option<&mut Subscription> {
        self.subscriptions.iter_mut().find(|s| s.is_current())
    }

    pub fn has_active_or_suspended_subscription(&self) -> bool {
        self.subscriptions.iter().any(|s| {
            matches!(
                s.status,
                SubscriptionStatus::Active | SubscriptionStatus::Suspended
            )
        })
    }
}
