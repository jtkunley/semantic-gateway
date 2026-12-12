//! Dispute lifecycle and recorded reasons / findings.

use super::ids::{ChargeId, DisputeId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DisputeStatus {
    Submitted,
    UnderReview,
    Approved,
    Rejected,
    Resolved,
}

impl DisputeStatus {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Rejected | Self::Resolved)
    }

    pub fn is_nonterminal(self) -> bool {
        !self.is_terminal()
    }

    pub fn is_open(self) -> bool {
        self.is_nonterminal()
    }
}

/// Why the customer opened the dispute (claim — not established fact).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisputeReason {
    DuplicateCharge,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispute {
    pub id: DisputeId,
    pub charge_id: ChargeId,
    pub reason: DisputeReason,
    pub status: DisputeStatus,
    /// Authorized synthetic reviewer finding when required (BIL-009).
    pub reviewer_finding: Option<String>,
    pub outcome_reason: Option<String>,
}

impl Dispute {
    pub fn submit(
        id: impl Into<DisputeId>,
        charge_id: impl Into<ChargeId>,
        reason: DisputeReason,
    ) -> Self {
        Self {
            id: id.into(),
            charge_id: charge_id.into(),
            reason,
            status: DisputeStatus::Submitted,
            reviewer_finding: None,
            outcome_reason: None,
        }
    }
}
