//! Resolved leaf command identifiers for dispatch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Billing(BillingCmd),
    Subscription(SubscriptionCmd),
    Account(AccountCmd),
    Support(SupportCmd),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BillingCmd {
    View,
    Dispute,
    Refund,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubscriptionCmd {
    Activate,
    Change,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountCmd {
    Update,
    Lock,
    Restore,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportCmd {
    Dispute(SupportDisputeCmd),
    Refund(SupportRefundCmd),
    Subscription(SupportSubscriptionCmd),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportDisputeCmd {
    BeginReview,
    Approve,
    Reject,
    Resolve,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportRefundCmd {
    Assess,
    Complete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportSubscriptionCmd {
    Suspend,
    Restore,
}
