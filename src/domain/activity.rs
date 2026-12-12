//! Inspectable business activity records (conceptual vocabulary).

use super::ids::ActivityId;

/// Named business activities from the rules vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityKind {
    SubscriptionActivated,
    SubscriptionPlanChanged,
    SubscriptionCancelled,
    SubscriptionSuspended,
    SubscriptionRestored,
    AccountLocked,
    AccountRestored,
    ProfileUpdated,
    DisputeSubmitted,
    DisputeReviewStarted,
    DisputeApproved,
    DisputeRejected,
    DisputeResolved,
    RefundRequested,
    RefundApproved,
    RefundRejected,
    RefundCompleted,
    ChargesViewed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusinessActivity {
    pub id: ActivityId,
    pub kind: ActivityKind,
    pub detail: String,
}

impl BusinessActivity {
    pub fn new(id: impl Into<ActivityId>, kind: ActivityKind, detail: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            kind,
            detail: detail.into(),
        }
    }
}
