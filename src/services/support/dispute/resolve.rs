//! dispute.resolve (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        activity = "dispute.resolve",
        customer = %session.customer_id,
        service = "support.dispute.resolve",
        "service invoked (not implemented)"
    );
    Outcome::clarification("dispute.resolve is not implemented yet")
}
