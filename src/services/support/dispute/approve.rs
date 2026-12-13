//! dispute.approve (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        activity = "dispute.approve",
        customer = %session.customer_id,
        service = "support.dispute.approve",
        "service invoked (not implemented)"
    );
    Outcome::clarification("dispute.approve is not implemented yet")
}
