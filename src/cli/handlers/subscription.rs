//! Subscription capability handlers (empty — log only).

use tracing::info;

pub fn activate() {
    info!(
        capability = "SUB-ACTIVATE",
        command = "subscription activate",
        "handler invoked (empty)"
    );
}

pub fn change() {
    info!(
        capability = "SUB-CHANGE",
        command = "subscription change",
        "handler invoked (empty)"
    );
}

pub fn cancel() {
    info!(
        capability = "SUB-CANCEL",
        command = "subscription cancel",
        "handler invoked (empty)"
    );
}
