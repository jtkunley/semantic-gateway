//! Refund request lifecycle (separate from charge financial state).

use super::ids::{ChargeId, RefundRequestId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RefundRequestStatus {
    Requested,
    Approved,
    Rejected,
    Completed,
}

impl RefundRequestStatus {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Rejected | Self::Completed)
    }

    pub fn is_nonterminal(self) -> bool {
        !self.is_terminal()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefundRequest {
    pub id: RefundRequestId,
    pub charge_id: ChargeId,
    pub status: RefundRequestStatus,
    pub outcome_reason: Option<String>,
    /// True when approval came from an approved dispute link (BIL-007 / BIL-011).
    pub authorized_by_dispute: bool,
}

impl RefundRequest {
    pub fn submit(id: impl Into<RefundRequestId>, charge_id: impl Into<ChargeId>) -> Self {
        Self {
            id: id.into(),
            charge_id: charge_id.into(),
            status: RefundRequestStatus::Requested,
            outcome_reason: None,
            authorized_by_dispute: false,
        }
    }
}
