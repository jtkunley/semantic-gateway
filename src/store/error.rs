//! Store-level errors (not business-rule rejections).

use std::fmt;

use crate::domain::{ChargeId, CustomerId, DisputeId, RefundRequestId, SubscriptionId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    CustomerNotFound(CustomerId),
    CustomerAlreadyExists(CustomerId),
    ChargeNotFound {
        customer_id: CustomerId,
        charge_id: ChargeId,
    },
    SubscriptionNotFound {
        customer_id: CustomerId,
        subscription_id: SubscriptionId,
    },
    RefundRequestNotFound {
        customer_id: CustomerId,
        refund_id: RefundRequestId,
    },
    DisputeNotFound {
        customer_id: CustomerId,
        dispute_id: DisputeId,
    },
    NoBaseline,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::CustomerNotFound(id) => write!(f, "customer not found: {id}"),
            StoreError::CustomerAlreadyExists(id) => {
                write!(f, "customer already exists: {id}")
            }
            StoreError::ChargeNotFound {
                customer_id,
                charge_id,
            } => write!(f, "charge {charge_id} not found for customer {customer_id}"),
            StoreError::SubscriptionNotFound {
                customer_id,
                subscription_id,
            } => write!(
                f,
                "subscription {subscription_id} not found for customer {customer_id}"
            ),
            StoreError::RefundRequestNotFound {
                customer_id,
                refund_id,
            } => write!(
                f,
                "refund request {refund_id} not found for customer {customer_id}"
            ),
            StoreError::DisputeNotFound {
                customer_id,
                dispute_id,
            } => write!(
                f,
                "dispute {dispute_id} not found for customer {customer_id}"
            ),
            StoreError::NoBaseline => f.write_str("no baseline snapshot to reset to"),
        }
    }
}

impl std::error::Error for StoreError {}
