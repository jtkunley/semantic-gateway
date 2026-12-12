//! Suspend subscription.

use tracing::info;

pub fn run() {
    info!(
        activity = "subscription.suspend",
        service = "support.subscription.suspend",
        "service invoked (empty)"
    );
}
