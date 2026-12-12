//! Reject dispute.

use tracing::info;

pub fn run() {
    info!(
        activity = "dispute.reject",
        service = "support.dispute.reject",
        "service invoked (empty)"
    );
}
