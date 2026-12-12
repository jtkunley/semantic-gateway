//! Complete simulated refund.

use tracing::info;

pub fn run() {
    info!(
        activity = "refund.complete",
        service = "support.refund.complete",
        "service invoked (empty)"
    );
}
