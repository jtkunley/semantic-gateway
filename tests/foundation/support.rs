//! Shared helpers for foundation flow tests.

use std::path::PathBuf;

use semantic_gateway::commands::tree::{AccountCmd, BillingCmd, Command};
use semantic_gateway::customers::{load_customer, LoadedCustomer};
use semantic_gateway::domain::{CustomerId, Outcome};
use semantic_gateway::services::{self, Session};

pub fn customers_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/customers")
}

pub fn load(handle: &str) -> LoadedCustomer {
    load_customer(customers_dir(), handle).unwrap_or_else(|err| {
        panic!("failed to load customer '{handle}': {err}");
    })
}

pub fn dispatch(loaded: &mut LoadedCustomer, command: Command, args: &[&str]) -> Outcome {
    let mut session = Session::new(CustomerId::new(loaded.handle.as_str()), &mut loaded.state);
    services::dispatch(&mut session, command, args)
}

pub fn billing_view() -> Command {
    Command::Billing(BillingCmd::View)
}

pub fn account_update() -> Command {
    Command::Account(AccountCmd::Update)
}

pub fn assert_success_contains(outcome: Outcome, needle: &str) {
    match outcome {
        Outcome::Success { message, .. } => {
            assert!(
                message.contains(needle),
                "expected success message to contain '{needle}', got:\n{message}"
            );
        }
        other => panic!("expected Success, got {other:?}"),
    }
}

pub fn assert_rejected(outcome: Outcome, rule: &str) {
    match outcome {
        Outcome::Rejected { rules, message } => {
            assert!(
                rules.iter().any(|r| *r == rule),
                "expected rule {rule} in {rules:?}; message={message}"
            );
        }
        other => panic!("expected Rejected({rule}), got {other:?}"),
    }
}
