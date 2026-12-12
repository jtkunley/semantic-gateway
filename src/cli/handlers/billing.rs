//! Billing capability handlers (empty — log only).

use tracing::info;

pub fn view() {
    info!(capability = "BIL-VIEW", command = "billing view", "handler invoked (empty)");
}

pub fn dispute() {
    info!(capability = "BIL-DISPUTE", command = "billing dispute", "handler invoked (empty)");
}

pub fn refund() {
    info!(capability = "BIL-REFUND", command = "billing refund", "handler invoked (empty)");
}
