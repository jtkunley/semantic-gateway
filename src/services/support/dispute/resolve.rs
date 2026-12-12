//! Resolve approved dispute.

use tracing::info;

pub fn run() {
    info!(
        activity = "dispute.resolve",
        service = "support.dispute.resolve",
        "service invoked (empty)"
    );
}
