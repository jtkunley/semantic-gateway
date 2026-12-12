//! SUB-ACTIVATE — activate a subscription.

use tracing::info;

pub fn run() {
    info!(
        capability = "SUB-ACTIVATE",
        service = "subscription.activate",
        "service invoked (empty)"
    );
}
