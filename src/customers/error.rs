//! Customer seed load and validation errors.

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum CustomerLoadError {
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

impl fmt::Display for CustomerLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CustomerLoadError::Io { path, source } => {
                write!(f, "failed to read customer {}: {source}", path.display())
            }
            CustomerLoadError::Parse { path, source } => {
                write!(f, "invalid JSON in {}: {source}", path.display())
            }
            CustomerLoadError::Invalid { path, message } => {
                write!(f, "invalid customer {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for CustomerLoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CustomerLoadError::Io { source, .. } => Some(source),
            CustomerLoadError::Parse { source, .. } => Some(source),
            CustomerLoadError::Invalid { .. } => None,
        }
    }
}
