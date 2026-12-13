//! refund.assess (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        activity = "refund.assess",
        customer = %session.customer_id,
        service = "support.refund.assess",
        "service invoked (not implemented)"
    );
    Outcome::clarification("refund.assess is not implemented yet")
}
