//! Resolve navigation path tokens to a node or leaf command.

use std::fmt;

use super::command::Command;
use super::node::NavNode;
use super::nodes::ROOT;
use super::path::{display_path, NavPath};

#[derive(Debug)]
pub enum ResolveError {
    Unknown { at: String, token: String },
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::Unknown { at, token } => {
                write!(f, "unknown command '{token}' at {at}")
            }
        }
    }
}

impl std::error::Error for ResolveError {}

/// Resolve `path` + additional tokens into a node path and optional leaf command.
pub fn resolve(path: &[String], tokens: &[&str]) -> Result<(NavPath, Option<Command>), ResolveError> {
    let mut node = &ROOT;
    let mut new_path = path.to_vec();

    for segment in path {
        node = child_named(node, segment).ok_or_else(|| ResolveError::Unknown {
            at: display_path(path),
            token: segment.clone(),
        })?;
    }

    for token in tokens {
        match child_named(node, token) {
            Some(child) => {
                node = child;
                new_path.push((*token).to_string());
            }
            None => {
                return Err(ResolveError::Unknown {
                    at: display_path(&new_path),
                    token: (*token).to_string(),
                });
            }
        }
    }

    if let Some(make) = node.leaf {
        Ok((new_path, Some(make())))
    } else {
        Ok((new_path, None))
    }
}

pub fn child_named<'a>(node: &'a NavNode, name: &str) -> Option<&'a NavNode> {
    node.children.iter().find(|c| c.name == name)
}

pub fn node_at(path: &[String]) -> Result<&'static NavNode, ResolveError> {
    let mut node = &ROOT;
    for (i, segment) in path.iter().enumerate() {
        node = child_named(node, segment).ok_or_else(|| ResolveError::Unknown {
            at: display_path(&path[..=i]),
            token: segment.clone(),
        })?;
    }
    Ok(node)
}
