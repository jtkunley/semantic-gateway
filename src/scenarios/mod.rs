//! JSON scenario fixtures loaded into the in-memory store.

mod convert;
mod error;
mod load;
mod model;

pub use error::ScenarioError;
pub use load::{load_scenario, LoadedScenario};
