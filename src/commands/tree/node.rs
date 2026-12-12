//! Navigation node shape for the command tree.

use super::command::Command;

#[derive(Debug, Clone, Copy)]
pub struct NavNode {
    pub name: &'static str,
    pub summary: &'static str,
    pub children: &'static [NavNode],
    pub leaf: Option<fn() -> Command>,
}
