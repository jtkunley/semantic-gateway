//! Root in-memory simulation state.

use std::collections::HashMap;

use crate::domain::{CalendarDate, Customer, CustomerId};

use super::snapshot::Snapshot;

/// Live business simulation — customers plus scenario effective date (GEN-010).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationState {
    effective_date: CalendarDate,
    customers: HashMap<CustomerId, Customer>,
    baseline: Option<Snapshot>,
}

impl SimulationState {
    pub fn new(effective_date: CalendarDate) -> Self {
        Self {
            effective_date,
            customers: HashMap::new(),
            baseline: None,
        }
    }

    pub fn effective_date(&self) -> CalendarDate {
        self.effective_date
    }

    pub fn set_effective_date(&mut self, date: CalendarDate) {
        self.effective_date = date;
    }

    pub fn customer_count(&self) -> usize {
        self.customers.len()
    }

    pub(super) fn customers(&self) -> &HashMap<CustomerId, Customer> {
        &self.customers
    }

    pub(super) fn customers_mut(&mut self) -> &mut HashMap<CustomerId, Customer> {
        &mut self.customers
    }

    pub(super) fn take_baseline(&mut self) -> Option<Snapshot> {
        self.baseline.take()
    }

    pub(super) fn set_baseline(&mut self, snapshot: Snapshot) {
        self.baseline = Some(snapshot);
    }

    pub(super) fn baseline(&self) -> Option<&Snapshot> {
        self.baseline.as_ref()
    }

    pub(super) fn replace_live(&mut self, effective_date: CalendarDate, customers: HashMap<CustomerId, Customer>) {
        self.effective_date = effective_date;
        self.customers = customers;
    }
}
