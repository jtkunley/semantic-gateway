//! SUB-CANCEL — cancel a subscription.

use tracing::info;

pub fn run() {
    info!(
        capability = "SUB-CANCEL",
        service = "subscription.cancel",
        "service invoked (empty)"
    );
}
