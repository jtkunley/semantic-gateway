//! Flow: sam (locked) → account update → rejected ACC-001.

use semantic_gateway::domain::CustomerId;

use super::support::{account_update, assert_rejected, dispatch, load};

#[test]
fn sam_locked_rejects_profile_update() {
    let mut loaded = load("sam");
    let before = loaded
        .state
        .customer(&CustomerId::new("sam"))
        .unwrap()
        .account
        .profile
        .clone();

    let outcome = dispatch(&mut loaded, account_update(), &["name", "Sam"]);
    assert_rejected(outcome, "ACC-001");

    let after = loaded
        .state
        .customer(&CustomerId::new("sam"))
        .unwrap()
        .account
        .profile
        .clone();
    assert_eq!(before, after, "locked update must not change profile");
}
