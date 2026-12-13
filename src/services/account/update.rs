//! ACC-UPDATE — update profile (ACC-001, ACC-003).

use tracing::info;

use crate::domain::{ActivityId, ActivityKind, Outcome};
use crate::rules::acc_001;
use crate::rules::acc_003::{self, ProfileField};
use crate::services::session::Session;

/// Args: `["name"|"email", "<value>", ...]` (value may contain spaces for name).
pub fn run(session: &mut Session<'_>, args: &[&str]) -> Outcome {
    info!(
        capability = "ACC-UPDATE",
        customer = %session.customer_id,
        service = "account.update",
        "service invoked"
    );

    let (field, value) = match parse_args(args) {
        Ok(pair) => pair,
        Err(outcome) => return outcome,
    };

    let customer = match session.state.customer(&session.customer_id) {
        Ok(c) => c.clone(),
        Err(err) => return Outcome::not_found(err.to_string()),
    };

    if let Some(rejected) = acc_001::reject_profile_update_if_locked(&customer.account) {
        return rejected;
    }

    let new_profile = match acc_003::apply_profile_field(&customer.account.profile, field, &value) {
        Ok(p) => p,
        Err(outcome) => return outcome,
    };

    if new_profile == customer.account.profile {
        return Outcome::no_change(format!(
            "{} already set to '{}'",
            field.as_str(),
            value
        ));
    }

    let mut updated = customer;
    updated.account.profile = new_profile;
    if let Err(err) = session.state.replace_customer(updated) {
        return Outcome::not_found(err.to_string());
    }

    let _ = session.state.record_activity_kind(
        &session.customer_id,
        ActivityId::new(format!("act-acc-update-{}", session.customer_id)),
        ActivityKind::ProfileUpdated,
        format!("updated {}", field.as_str()),
    );

    Outcome::success(format!("updated {} to '{}'", field.as_str(), value))
}

fn parse_args(args: &[&str]) -> Result<(ProfileField, String), Outcome> {
    if args.is_empty() {
        return Err(Outcome::clarification(
            "usage: update name <display name> | update email <address>",
        ));
    }
    let field = ProfileField::parse(args[0]).ok_or_else(|| {
        Outcome::rejected(
            &["ACC-003"],
            format!(
                "unsupported profile field '{}'; use name or email",
                args[0]
            ),
        )
    })?;
    if args.len() < 2 {
        return Err(Outcome::clarification(format!(
            "missing value for {}",
            field.as_str()
        )));
    }
    let value = args[1..].join(" ");
    Ok((field, value))
}

#[cfg(test)]
mod tests {
    use crate::customers::load_customer;
    use crate::domain::{CustomerId, Outcome};
    use crate::services::session::Session;

    use super::*;

    #[test]
    fn alex_can_update_email() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/customers");
        let mut loaded = load_customer(&dir, "alex").unwrap();
        let mut session = Session::new(CustomerId::new("alex"), &mut loaded.state);
        let outcome = run(&mut session, &["email", "alex.new@example.test"]);
        assert!(matches!(outcome, Outcome::Success { .. }));
        let email = loaded
            .state
            .customer(&CustomerId::new("alex"))
            .unwrap()
            .account
            .profile
            .email();
        assert_eq!(email, "alex.new@example.test");
    }

    #[test]
    fn sam_locked_rejects_update() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/customers");
        let mut loaded = load_customer(&dir, "sam").unwrap();
        let mut session = Session::new(CustomerId::new("sam"), &mut loaded.state);
        let outcome = run(&mut session, &["name", "Sam"]);
        match outcome {
            Outcome::Rejected { rules, .. } => assert_eq!(rules, vec!["ACC-001"]),
            other => panic!("expected reject, got {other:?}"),
        }
    }
}
