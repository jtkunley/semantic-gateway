//! Load scenario JSON from disk into a simulation store.

use std::fs;
use std::path::{Path, PathBuf};

use tracing::info;

use crate::store::SimulationState;

use super::convert::{scenario_to_state, ConvertedScenario};
use super::error::ScenarioError;
use super::model::ScenarioFile;

/// Resolved scenario after load + baseline capture.
#[derive(Debug)]
pub struct LoadedScenario {
    pub id: String,
    pub description: Option<String>,
    pub path: PathBuf,
    pub state: SimulationState,
}

/// Load `{data_dir}/{scenario}.json`, build state, and capture baseline for reset.
pub fn load_scenario(
    data_dir: impl AsRef<Path>,
    scenario: &str,
) -> Result<LoadedScenario, ScenarioError> {
    let name = scenario.trim().trim_end_matches(".json");
    let path = data_dir.as_ref().join(format!("{name}.json"));
    let raw = fs::read_to_string(&path).map_err(|source| ScenarioError::Io {
        path: path.clone(),
        source,
    })?;
    let file: ScenarioFile = serde_json::from_str(&raw).map_err(|source| ScenarioError::Parse {
        path: path.clone(),
        source,
    })?;

    let converted = scenario_to_state(file, &path)?;
    let ConvertedScenario {
        id,
        description,
        mut state,
    } = converted;
    state.capture_baseline();

    info!(
        scenario_id = %id,
        path = %path.display(),
        customers = state.customer_count(),
        effective_date = %state.effective_date(),
        "scenario loaded"
    );

    Ok(LoadedScenario {
        id,
        description,
        path,
        state,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/scenarios")
    }

    #[test]
    fn loads_sc_01() {
        let loaded = load_scenario(data_dir(), "sc-01").unwrap();
        assert_eq!(loaded.id, "SC-01");
        assert_eq!(loaded.state.customer_count(), 1);
        let customer = loaded
            .state
            .customer(&crate::domain::CustomerId::new("cust-1"))
            .unwrap();
        assert!(customer.current_subscription().is_none());
        assert!(customer.charges.is_empty());
        assert!(loaded.state.has_baseline());
    }

    #[test]
    fn loads_sc_02_with_subscription_and_charge() {
        let loaded = load_scenario(data_dir(), "sc-02").unwrap();
        assert_eq!(loaded.id, "SC-02");
        let customer = loaded
            .state
            .customer(&crate::domain::CustomerId::new("cust-1"))
            .unwrap();
        assert!(customer.current_subscription().unwrap().is_active());
        assert_eq!(customer.charges.len(), 1);
        assert_eq!(customer.charges[0].id.as_str(), "CH001");
    }
}
