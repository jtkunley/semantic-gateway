//! BIL-DISPUTE — dispute a charge.

use tracing::info;

pub fn run() {
    info!(capability = "BIL-DISPUTE", service = "billing.dispute", "service invoked (empty)");
}
