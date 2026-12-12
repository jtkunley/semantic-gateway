//! Load a canned customer account by handle into the store.

use std::fs;
use std::path::{Path, PathBuf};

use tracing::info;

use crate::store::SimulationState;

use super::convert::{customer_to_state, ConvertedCustomer};
use super::error::CustomerLoadError;
use super::model::CustomerFile;

/// Session seeded from a canned customer JSON file.
#[derive(Debug)]
pub struct LoadedCustomer {
    pub handle: String,
    pub setup: String,
    pub path: PathBuf,
    pub state: SimulationState,
}

/// Load `{data_dir}/{handle}.json`, build state, and capture baseline for reset.
///
/// Example: `data/customers/jordan.json` ← `load_customer(..., "jordan")`
pub fn load_customer(
    data_dir: impl AsRef<Path>,
    handle: &str,
) -> Result<LoadedCustomer, CustomerLoadError> {
    let handle = handle.trim().trim_end_matches(".json");
    let path = data_dir.as_ref().join(format!("{handle}.json"));
    let raw = fs::read_to_string(&path).map_err(|source| CustomerLoadError::Io {
        path: path.clone(),
        source,
    })?;
    let file: CustomerFile = serde_json::from_str(&raw).map_err(|source| CustomerLoadError::Parse {
        path: path.clone(),
        source,
    })?;

    if file.handle.trim() != handle {
        return Err(CustomerLoadError::Invalid {
            path: path.clone(),
            message: format!(
                "file handle '{}' does not match requested handle '{handle}'",
                file.handle
            ),
        });
    }

    let ConvertedCustomer {
        handle,
        setup,
        mut state,
    } = customer_to_state(file, &path)?;
    state.capture_baseline();

    info!(
        customer = %handle,
        setup = %setup,
        path = %path.display(),
        effective_date = %state.effective_date(),
        "customer loaded"
    );

    Ok(LoadedCustomer {
        handle,
        setup,
        path,
        state,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{AccountStatus, CustomerId};

    fn data_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/customers")
    }

    #[test]
    fn loads_alex() {
        let loaded = load_customer(data_dir(), "alex").unwrap();
        assert_eq!(loaded.handle, "alex");
        assert_eq!(loaded.setup, "active-no-subscription");
        let customer = loaded
            .state
            .customer(&CustomerId::new("alex"))
            .unwrap();
        assert!(customer.current_subscription().is_none());
        assert!(loaded.state.has_baseline());
    }

    #[test]
    fn loads_jordan_with_charge() {
        let loaded = load_customer(data_dir(), "jordan").unwrap();
        let customer = loaded
            .state
            .customer(&CustomerId::new("jordan"))
            .unwrap();
        assert!(customer.current_subscription().unwrap().is_active());
        assert_eq!(customer.charges.len(), 1);
    }

    #[test]
    fn loads_sam_locked() {
        let loaded = load_customer(data_dir(), "sam").unwrap();
        let customer = loaded.state.customer(&CustomerId::new("sam")).unwrap();
        assert_eq!(customer.account.status, AccountStatus::Locked);
        assert!(!customer.account.identity_verified);
        assert!(customer.current_subscription().unwrap().is_active());
    }
}
