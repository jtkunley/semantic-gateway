//! subscription.restore (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        activity = "subscription.restore",
        customer = %session.customer_id,
        service = "support.subscription.restore",
        "service invoked (not implemented)"
    );
    Outcome::clarification("subscription.restore is not implemented yet")
}
