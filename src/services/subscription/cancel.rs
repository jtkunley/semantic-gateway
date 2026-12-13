//! SUB-CANCEL (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        capability = "SUB-CANCEL",
        customer = %session.customer_id,
        service = "subscription.cancel",
        "service invoked (not implemented)"
    );
    Outcome::clarification("SUB-CANCEL is not implemented yet")
}
