//! Subscription services (empty — log only).

use tracing::info;

pub fn activate() {
    info!(
        capability = "SUB-ACTIVATE",
        service = "subscription.activate",
        "service invoked (empty)"
    );
}

pub fn change() {
    info!(
        capability = "SUB-CHANGE",
        service = "subscription.change",
        "service invoked (empty)"
    );
}

pub fn cancel() {
    info!(
        capability = "SUB-CANCEL",
        service = "subscription.cancel",
        "service invoked (empty)"
    );
}
