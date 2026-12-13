//! Flow: jordan → billing view → settled charge listed.

use semantic_gateway::domain::Outcome;

use super::support::{billing_view, dispatch, load};

#[test]
fn jordan_billing_view_shows_settled_charge() {
    let mut loaded = load("jordan");
    let outcome = dispatch(&mut loaded, billing_view(), &[]);
    match outcome {
        Outcome::Success { message, .. } => {
            assert!(message.contains("CH-JORDAN-001"));
            assert!(message.contains("settled"));
        }
        other => panic!("expected Success, got {other:?}"),
    }
}
