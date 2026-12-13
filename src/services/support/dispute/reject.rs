//! dispute.reject (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        activity = "dispute.reject",
        customer = %session.customer_id,
        service = "support.dispute.reject",
        "service invoked (not implemented)"
    );
    Outcome::clarification("dispute.reject is not implemented yet")
}
