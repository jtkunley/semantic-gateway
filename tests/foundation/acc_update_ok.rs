//! Flow: alex → account update email → profile changed in store.

use semantic_gateway::domain::CustomerId;

use super::support::{account_update, assert_success_contains, dispatch, load};

#[test]
fn alex_can_update_email() {
    let mut loaded = load("alex");
    let outcome = dispatch(
        &mut loaded,
        account_update(),
        &["email", "alex.new@example.test"],
    );
    assert_success_contains(outcome, "updated email");

    let email = loaded
        .state
        .customer(&CustomerId::new("alex"))
        .unwrap()
        .account
        .profile
        .email();
    assert_eq!(email, "alex.new@example.test");
}
