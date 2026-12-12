//! Assess refund request.

use tracing::info;

pub fn run() {
    info!(
        activity = "refund.assess",
        service = "support.refund.assess",
        "service invoked (empty)"
    );
}
