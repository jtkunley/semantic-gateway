//! Per-request session: acting customer + mutable store.

use crate::domain::CustomerId;
use crate::store::SimulationState;

pub struct Session<'a> {
    pub customer_id: CustomerId,
    pub state: &'a mut SimulationState,
}

impl<'a> Session<'a> {
    pub fn new(customer_id: impl Into<CustomerId>, state: &'a mut SimulationState) -> Self {
        Self {
            customer_id: customer_id.into(),
            state,
        }
    }
}
