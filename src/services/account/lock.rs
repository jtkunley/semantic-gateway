//! ACC-LOCK (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        capability = "ACC-LOCK",
        customer = %session.customer_id,
        service = "account.lock",
        "service invoked (not implemented)"
    );
    Outcome::clarification("ACC-LOCK is not implemented yet")
}
