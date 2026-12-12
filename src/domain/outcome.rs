//! Operational outcome vocabulary from the business rules.

use super::activity::BusinessActivity;

/// Result of evaluating or executing a business operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Specified state produced; optional activity recorded.
    Success {
        activity: Option<BusinessActivity>,
        message: String,
    },
    /// Desired state already holds or equivalent request exists — no duplicate effect.
    NoChange {
        message: String,
    },
    /// Rule or authority failed; protected state unchanged.
    Rejected {
        rules: Vec<&'static str>,
        message: String,
    },
    /// Ambiguous reference (GEN-003).
    Clarification {
        message: String,
    },
    /// Explicit unknown reference (GEN-003).
    NotFound {
        message: String,
    },
    /// Eligible mutation proposed; awaiting explicit confirmation (CMP-001).
    ConfirmationRequired {
        message: String,
    },
    /// Accepted into a nonterminal lifecycle state.
    Pending {
        message: String,
    },
}

impl Outcome {
    pub fn success(message: impl Into<String>) -> Self {
        Self::Success {
            activity: None,
            message: message.into(),
        }
    }

    pub fn success_with(activity: BusinessActivity, message: impl Into<String>) -> Self {
        Self::Success {
            activity: Some(activity),
            message: message.into(),
        }
    }

    pub fn no_change(message: impl Into<String>) -> Self {
        Self::NoChange {
            message: message.into(),
        }
    }

    pub fn rejected(rules: &[&'static str], message: impl Into<String>) -> Self {
        Self::Rejected {
            rules: rules.to_vec(),
            message: message.into(),
        }
    }

    pub fn clarification(message: impl Into<String>) -> Self {
        Self::Clarification {
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound {
            message: message.into(),
        }
    }

    pub fn mutates_protected_state(&self) -> bool {
        matches!(self, Self::Success { .. })
    }
}
