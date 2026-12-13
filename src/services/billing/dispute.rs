//! BIL-DISPUTE (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        capability = "BIL-DISPUTE",
        customer = %session.customer_id,
        service = "billing.dispute",
        "service invoked (not implemented)"
    );
    Outcome::clarification("BIL-DISPUTE is not implemented yet")
}
