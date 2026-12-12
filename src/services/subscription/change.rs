//! SUB-CHANGE — change subscription plan.

use tracing::info;

pub fn run() {
    info!(
        capability = "SUB-CHANGE",
        service = "subscription.change",
        "service invoked (empty)"
    );
}
