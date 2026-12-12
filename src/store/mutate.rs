//! Apply state changes after business rules have authorized them.

use crate::domain::{
    ActivityKind, BusinessActivity, Charge, Customer, CustomerId, Dispute, RefundRequest,
    Subscription,
};

use super::error::StoreError;
use super::state::SimulationState;

impl SimulationState {
    pub fn insert_customer(&mut self, customer: Customer) -> Result<(), StoreError> {
        let id = customer.id.clone();
        if self.customers().contains_key(&id) {
            return Err(StoreError::CustomerAlreadyExists(id));
        }
        self.customers_mut().insert(id, customer);
        Ok(())
    }

    pub fn replace_customer(&mut self, customer: Customer) -> Result<(), StoreError> {
        let id = customer.id.clone();
        if !self.customers().contains_key(&id) {
            return Err(StoreError::CustomerNotFound(id));
        }
        self.customers_mut().insert(id, customer);
        Ok(())
    }

    pub fn customer_mut(&mut self, id: &CustomerId) -> Result<&mut Customer, StoreError> {
        self.customers_mut()
            .get_mut(id)
            .ok_or_else(|| StoreError::CustomerNotFound(id.clone()))
    }

    pub fn add_subscription(
        &mut self,
        customer_id: &CustomerId,
        subscription: Subscription,
    ) -> Result<(), StoreError> {
        self.customer_mut(customer_id)?.subscriptions.push(subscription);
        Ok(())
    }

    pub fn add_charge(&mut self, customer_id: &CustomerId, charge: Charge) -> Result<(), StoreError> {
        self.customer_mut(customer_id)?.charges.push(charge);
        Ok(())
    }

    pub fn add_refund_request(
        &mut self,
        customer_id: &CustomerId,
        request: RefundRequest,
    ) -> Result<(), StoreError> {
        self.customer_mut(customer_id)?
            .refund_requests
            .push(request);
        Ok(())
    }

    pub fn add_dispute(
        &mut self,
        customer_id: &CustomerId,
        dispute: Dispute,
    ) -> Result<(), StoreError> {
        self.customer_mut(customer_id)?.disputes.push(dispute);
        Ok(())
    }

    pub fn record_activity(
        &mut self,
        customer_id: &CustomerId,
        activity: BusinessActivity,
    ) -> Result<(), StoreError> {
        self.customer_mut(customer_id)?.activities.push(activity);
        Ok(())
    }

    pub fn record_activity_kind(
        &mut self,
        customer_id: &CustomerId,
        id: impl Into<crate::domain::ActivityId>,
        kind: ActivityKind,
        detail: impl Into<String>,
    ) -> Result<(), StoreError> {
        self.record_activity(customer_id, BusinessActivity::new(id, kind, detail))
    }
}
