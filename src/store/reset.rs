//! Capture and restore scenario baselines (F-A27).

use super::error::StoreError;
use super::snapshot::Snapshot;
use super::state::SimulationState;

impl SimulationState {
    /// Store a deep copy of the current live state as the reset baseline.
    /// Replaces any previous baseline.
    pub fn capture_baseline(&mut self) {
        let snapshot = Snapshot::new(self.effective_date(), self.customers().clone());
        self.set_baseline(snapshot);
    }

    pub fn has_baseline(&self) -> bool {
        self.baseline().is_some()
    }

    /// Restore live state from the captured baseline. Baseline itself is kept.
    pub fn reset(&mut self) -> Result<(), StoreError> {
        let snapshot = self.baseline().cloned().ok_or(StoreError::NoBaseline)?;
        self.replace_live(snapshot.effective_date, snapshot.customers);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::{
        Account, AccountId, AccountStatus, CalendarDate, Customer, CustomerId, Plan, Profile,
        Subscription, SubscriptionId,
    };

    use super::*;

    fn sample_state() -> SimulationState {
        let date = CalendarDate::try_new(2024, 6, 15).unwrap();
        let mut state = SimulationState::new(date);
        let profile = Profile::try_new("Alex", "alex@example.test").unwrap();
        let account = Account::new(AccountId::new("acc-1"), profile);
        let customer = Customer::new(CustomerId::new("cust-1"), account);
        state.insert_customer(customer).unwrap();
        state
    }

    #[test]
    fn reset_restores_captured_baseline() {
        let mut state = sample_state();
        state.capture_baseline();

        state
            .add_subscription(
                &CustomerId::new("cust-1"),
                Subscription::activate(SubscriptionId::new("sub-1"), Plan::Basic),
            )
            .unwrap();
        assert!(state
            .customer(&CustomerId::new("cust-1"))
            .unwrap()
            .current_subscription()
            .is_some());

        state.reset().unwrap();
        let customer = state.customer(&CustomerId::new("cust-1")).unwrap();
        assert!(customer.current_subscription().is_none());
        assert_eq!(customer.account.status, AccountStatus::Active);
        assert!(state.has_baseline());
    }

    #[test]
    fn reset_without_baseline_errors() {
        let mut state = sample_state();
        assert_eq!(state.reset(), Err(StoreError::NoBaseline));
    }
}
