//! subscription.suspend (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        activity = "subscription.suspend",
        customer = %session.customer_id,
        service = "support.subscription.suspend",
        "service invoked (not implemented)"
    );
    Outcome::clarification("subscription.suspend is not implemented yet")
}
