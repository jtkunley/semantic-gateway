//! BIL-REFUND — request a refund.

use tracing::info;

pub fn run() {
    info!(capability = "BIL-REFUND", service = "billing.refund", "service invoked (empty)");
}
