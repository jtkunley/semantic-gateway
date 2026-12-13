//! Flow: alex → billing view → empty charge history (BIL-010).

use super::support::{assert_success_contains, billing_view, dispatch, load};

#[test]
fn alex_billing_view_empty_history() {
    let mut loaded = load("alex");
    let outcome = dispatch(&mut loaded, billing_view(), &[]);
    assert_success_contains(outcome, "No charges.");
}
