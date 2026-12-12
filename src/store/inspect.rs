//! Read-only access to simulation state.

use crate::domain::{
    Charge, ChargeId, Customer, CustomerId, Dispute, DisputeId, RefundRequest, RefundRequestId,
    Subscription, SubscriptionId,
};

use super::error::StoreError;
use super::state::SimulationState;

impl SimulationState {
    pub fn customer(&self, id: &CustomerId) -> Result<&Customer, StoreError> {
        self.customers()
            .get(id)
            .ok_or_else(|| StoreError::CustomerNotFound(id.clone()))
    }

    pub fn customer_ids(&self) -> impl Iterator<Item = &CustomerId> {
        self.customers().keys()
    }

    pub fn charge<'a>(
        &'a self,
        customer_id: &CustomerId,
        charge_id: &ChargeId,
    ) -> Result<&'a Charge, StoreError> {
        let customer = self.customer(customer_id)?;
        customer.charges.iter().find(|c| &c.id == charge_id).ok_or_else(|| {
            StoreError::ChargeNotFound {
                customer_id: customer_id.clone(),
                charge_id: charge_id.clone(),
            }
        })
    }

    pub fn subscription<'a>(
        &'a self,
        customer_id: &CustomerId,
        subscription_id: &SubscriptionId,
    ) -> Result<&'a Subscription, StoreError> {
        let customer = self.customer(customer_id)?;
        customer
            .subscriptions
            .iter()
            .find(|s| &s.id == subscription_id)
            .ok_or_else(|| StoreError::SubscriptionNotFound {
                customer_id: customer_id.clone(),
                subscription_id: subscription_id.clone(),
            })
    }

    pub fn refund_request<'a>(
        &'a self,
        customer_id: &CustomerId,
        refund_id: &RefundRequestId,
    ) -> Result<&'a RefundRequest, StoreError> {
        let customer = self.customer(customer_id)?;
        customer
            .refund_requests
            .iter()
            .find(|r| &r.id == refund_id)
            .ok_or_else(|| StoreError::RefundRequestNotFound {
                customer_id: customer_id.clone(),
                refund_id: refund_id.clone(),
            })
    }

    pub fn dispute<'a>(
        &'a self,
        customer_id: &CustomerId,
        dispute_id: &DisputeId,
    ) -> Result<&'a Dispute, StoreError> {
        let customer = self.customer(customer_id)?;
        customer
            .disputes
            .iter()
            .find(|d| &d.id == dispute_id)
            .ok_or_else(|| StoreError::DisputeNotFound {
                customer_id: customer_id.clone(),
                dispute_id: dispute_id.clone(),
            })
    }
}
