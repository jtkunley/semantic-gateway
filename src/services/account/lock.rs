//! ACC-LOCK — lock account.

use tracing::info;

pub fn run() {
    info!(capability = "ACC-LOCK", service = "account.lock", "service invoked (empty)");
}
