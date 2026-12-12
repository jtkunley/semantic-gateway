//! Scenario load and validation errors.

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum ScenarioError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
    Invalid {
        path: PathBuf,
        message: String,
    },
}

impl fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScenarioError::Io { path, source } => {
                write!(f, "failed to read scenario {}: {source}", path.display())
            }
            ScenarioError::Parse { path, source } => {
                write!(f, "invalid JSON in {}: {source}", path.display())
            }
            ScenarioError::Invalid { path, message } => {
                write!(f, "invalid scenario {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for ScenarioError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ScenarioError::Io { source, .. } => Some(source),
            ScenarioError::Parse { source, .. } => Some(source),
            ScenarioError::Invalid { .. } => None,
        }
    }
}
