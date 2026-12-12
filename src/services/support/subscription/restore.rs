//! Restore suspended subscription.

use tracing::info;

pub fn run() {
    info!(
        activity = "subscription.restore",
        service = "support.subscription.restore",
        "service invoked (empty)"
    );
}
