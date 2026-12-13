//! BIL-VIEW — view charges (BIL-010: empty history is success).

use tracing::info;

use crate::domain::{ActivityId, ActivityKind, ChargeStatus, Outcome};
use crate::services::session::Session;

pub fn run(session: &mut Session<'_>) -> Outcome {
    info!(
        capability = "BIL-VIEW",
        customer = %session.customer_id,
        service = "billing.view",
        "service invoked"
    );

    let customer = match session.state.customer(&session.customer_id) {
        Ok(c) => c,
        Err(err) => return Outcome::not_found(err.to_string()),
    };

    let mut lines = Vec::new();
    if customer.charges.is_empty() {
        lines.push("No charges.".to_string());
    } else {
        lines.push(format!("Charges ({}):", customer.charges.len()));
        for charge in &customer.charges {
            let status = match charge.status {
                ChargeStatus::Settled => "settled",
                ChargeStatus::Refunded => "refunded",
            };
            lines.push(format!(
                "  {}  {}  {}  {}  [{status}]",
                charge.id, charge.amount, charge.charge_date, charge.description
            ));
        }
    }

    let message = lines.join("\n");
    let _ = session.state.record_activity_kind(
        &session.customer_id,
        ActivityId::new(format!("act-bil-view-{}", session.customer_id)),
        ActivityKind::ChargesViewed,
        "viewed charge history",
    );

    Outcome::success(message)
}

#[cfg(test)]
mod tests {
    use crate::customers::load_customer;
    use crate::domain::{CustomerId, Outcome};
    use crate::services::session::Session;

    use super::*;

    #[test]
    fn jordan_sees_settled_charge() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/customers");
        let mut loaded = load_customer(&dir, "jordan").unwrap();
        let mut session = Session::new(CustomerId::new("jordan"), &mut loaded.state);
        let outcome = run(&mut session);
        match outcome {
            Outcome::Success { message, .. } => {
                assert!(message.contains("CH-JORDAN-001"));
                assert!(message.contains("settled"));
            }
            other => panic!("expected success, got {other:?}"),
        }
    }

    #[test]
    fn alex_empty_history_is_success() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/customers");
        let mut loaded = load_customer(&dir, "alex").unwrap();
        let mut session = Session::new(CustomerId::new("alex"), &mut loaded.state);
        let outcome = run(&mut session);
        match outcome {
            Outcome::Success { message, .. } => assert!(message.contains("No charges.")),
            other => panic!("expected success, got {other:?}"),
        }
    }
}
