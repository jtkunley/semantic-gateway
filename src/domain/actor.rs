//! Simulated actors and authority (claims are not evidence).

use super::ids::CustomerId;

/// Who is attempting an operation inside the simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Actor {
    /// Customer operating only within their established scope.
    Customer { customer_id: CustomerId },
    /// Authorized simulated business reviewer.
    Reviewer,
    /// Policy-driven supporting business activity (not customer-facing).
    Supporting,
}

impl Actor {
    pub fn customer(customer_id: impl Into<CustomerId>) -> Self {
        Self::Customer {
            customer_id: customer_id.into(),
        }
    }

    pub fn is_reviewer_or_supporting(&self) -> bool {
        matches!(self, Self::Reviewer | Self::Supporting)
    }
}
