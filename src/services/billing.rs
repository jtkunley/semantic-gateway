//! Billing services (empty — log only).

use tracing::info;

pub fn view() {
    info!(capability = "BIL-VIEW", service = "billing.view", "service invoked (empty)");
}

pub fn dispute() {
    info!(capability = "BIL-DISPUTE", service = "billing.dispute", "service invoked (empty)");
}

pub fn refund() {
    info!(capability = "BIL-REFUND", service = "billing.refund", "service invoked (empty)");
}
