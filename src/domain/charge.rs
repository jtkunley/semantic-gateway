//! Historical simulated charges (Settled | Refunded).

use super::date::CalendarDate;
use super::ids::ChargeId;
use super::money::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChargeStatus {
    Settled,
    Refunded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Charge {
    pub id: ChargeId,
    pub amount: Money,
    pub charge_date: CalendarDate,
    pub description: String,
    /// Optional service / billing-period reference (used by BIL-008 duplicate evidence).
    pub billing_period: Option<String>,
    pub status: ChargeStatus,
}

impl Charge {
    pub fn settled(
        id: impl Into<ChargeId>,
        amount: Money,
        charge_date: CalendarDate,
        description: impl Into<String>,
        billing_period: Option<String>,
    ) -> Self {
        Self {
            id: id.into(),
            amount,
            charge_date,
            description: description.into(),
            billing_period,
            status: ChargeStatus::Settled,
        }
    }

    pub fn is_settled(&self) -> bool {
        self.status == ChargeStatus::Settled
    }

    pub fn is_refunded(&self) -> bool {
        self.status == ChargeStatus::Refunded
    }
}
