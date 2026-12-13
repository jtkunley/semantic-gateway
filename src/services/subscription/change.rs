//! SUB-CHANGE (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        capability = "SUB-CHANGE",
        customer = %session.customer_id,
        service = "subscription.change",
        "service invoked (not implemented)"
    );
    Outcome::clarification("SUB-CHANGE is not implemented yet")
}
