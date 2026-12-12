//! Begin dispute review.

use tracing::info;

pub fn run() {
    info!(
        activity = "dispute.begin-review",
        service = "support.dispute.begin_review",
        "service invoked (empty)"
    );
}
