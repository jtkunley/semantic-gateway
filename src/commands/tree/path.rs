//! Prompt navigation path helpers.

/// Path segments from the prompt root (e.g. `["billing"]` or `["support", "dispute"]`).
pub type NavPath = Vec<String>;

pub fn display_path(path: &[String]) -> String {
    if path.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", path.join("/"))
    }
}
