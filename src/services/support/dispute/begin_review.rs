//! dispute.begin-review (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        activity = "dispute.begin-review",
        customer = %session.customer_id,
        service = "support.dispute.begin_review",
        "service invoked (not implemented)"
    );
    Outcome::clarification("dispute.begin-review is not implemented yet")
}
