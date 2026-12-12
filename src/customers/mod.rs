//! Canned customer accounts loaded by handle into the in-memory store.

mod convert;
mod error;
mod load;
mod model;

pub use error::CustomerLoadError;
pub use load::{load_customer, LoadedCustomer};
