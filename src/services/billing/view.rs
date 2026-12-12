//! BIL-VIEW — view charges.

use tracing::info;

pub fn run() {
    info!(capability = "BIL-VIEW", service = "billing.view", "service invoked (empty)");
}
