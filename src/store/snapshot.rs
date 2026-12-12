//! Immutable baseline copy of simulation state for reset (F-A27).

use std::collections::HashMap;

use crate::domain::{CalendarDate, Customer, CustomerId};

/// Captured scenario conditions — restored wholesale by [`super::SimulationState::reset`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub effective_date: CalendarDate,
    pub customers: HashMap<CustomerId, Customer>,
}

impl Snapshot {
    pub fn new(
        effective_date: CalendarDate,
        customers: HashMap<CustomerId, Customer>,
    ) -> Self {
        Self {
            effective_date,
            customers,
        }
    }
}
