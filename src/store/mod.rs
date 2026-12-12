//! In-memory simulation store — hold, inspect, mutate, and reset state.
//!
//! Does not enforce business eligibility; callers (rules/services) decide.

mod error;
mod inspect;
mod mutate;
mod reset;
mod snapshot;
mod state;

pub use error::StoreError;
pub use snapshot::Snapshot;
pub use state::SimulationState;
