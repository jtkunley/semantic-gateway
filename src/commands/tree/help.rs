//! Format help text for the current navigation location.

use super::path::display_path;
use super::resolve::node_at;

pub fn format_help(path: &[String]) -> String {
    let node = match node_at(path) {
        Ok(n) => n,
        Err(e) => return e.to_string(),
    };

    let mut lines = Vec::new();
    lines.push(format!("Location: {}", display_path(path)));
    if !node.summary.is_empty() {
        lines.push(node.summary.to_string());
    }
    lines.push(String::new());
    lines.push("Navigation:".to_string());
    lines.push("  help                 show commands here".to_string());
    lines.push("  back | ..            go up one level".to_string());
    lines.push("  / | root             go to root".to_string());
    lines.push("  quit | exit          leave the prompt".to_string());
    lines.push(String::new());

    if node.children.is_empty() {
        lines.push("No subcommands.".to_string());
    } else {
        lines.push("Commands:".to_string());
        let width = node
            .children
            .iter()
            .map(|c| c.name.len())
            .max()
            .unwrap_or(0);
        for child in node.children {
            lines.push(format!(
                "  {:width$}  {}",
                child.name,
                child.summary,
                width = width
            ));
        }
    }

    lines.join("\n")
}
