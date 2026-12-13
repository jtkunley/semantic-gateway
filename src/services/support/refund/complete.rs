//! refund.complete (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        activity = "refund.complete",
        customer = %session.customer_id,
        service = "support.refund.complete",
        "service invoked (not implemented)"
    );
    Outcome::clarification("refund.complete is not implemented yet")
}
