//! ACC-RESTORE (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        capability = "ACC-RESTORE",
        customer = %session.customer_id,
        service = "account.restore",
        "service invoked (not implemented)"
    );
    Outcome::clarification("ACC-RESTORE is not implemented yet")
}
