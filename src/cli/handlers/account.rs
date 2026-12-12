//! Account capability handlers (empty — log only).

use tracing::info;

pub fn update() {
    info!(capability = "ACC-UPDATE", command = "account update", "handler invoked (empty)");
}

pub fn lock() {
    info!(capability = "ACC-LOCK", command = "account lock", "handler invoked (empty)");
}

pub fn restore() {
    info!(capability = "ACC-RESTORE", command = "account restore", "handler invoked (empty)");
}
