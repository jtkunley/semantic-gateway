//! Account services (empty — log only).

use tracing::info;

pub fn update() {
    info!(capability = "ACC-UPDATE", service = "account.update", "service invoked (empty)");
}

pub fn lock() {
    info!(capability = "ACC-LOCK", service = "account.lock", "service invoked (empty)");
}

pub fn restore() {
    info!(capability = "ACC-RESTORE", service = "account.restore", "service invoked (empty)");
}
