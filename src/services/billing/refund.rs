//! BIL-REFUND (not implemented yet).

use tracing::info;

use crate::domain::Outcome;
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        capability = "BIL-REFUND",
        customer = %session.customer_id,
        service = "billing.refund",
        "service invoked (not implemented)"
    );
    Outcome::clarification("BIL-REFUND is not implemented yet")
}
