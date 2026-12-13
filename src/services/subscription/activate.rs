//! SUB-ACTIVATE (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        capability = "SUB-ACTIVATE",
        customer = %session.customer_id,
        service = "subscription.activate",
        "service invoked (not implemented)"
    );
    Outcome::clarification("SUB-ACTIVATE is not implemented yet")
}
