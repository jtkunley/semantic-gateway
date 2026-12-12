//! ACC-RESTORE — restore account access.

use tracing::info;

pub fn run() {
    info!(capability = "ACC-RESTORE", service = "account.restore", "service invoked (empty)");
}
