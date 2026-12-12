//! Approve dispute.

use tracing::info;

pub fn run() {
    info!(
        activity = "dispute.approve",
        service = "support.dispute.approve",
        "service invoked (empty)"
    );
}
