//! What the index of projects shows as a project's type.
//!
//! Plain data, so that the host build tests it; the screens exist only in the wasm build.

/// Whether a project with this status can still go on.
pub fn is_open(status: &str) -> bool {
    matches!(status, "draft" | "active" | "paused")
}

/// The project's type in the index. An open project without one says so, one that was started
/// included, and the search finds it.
pub fn type_label(status: &str, code: Option<&str>) -> String {
    match code {
        Some(code) => code.to_owned(),
        None if is_open(status) => "needs a type".to_owned(),
        None => "—".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_open_project_without_a_type_says_so() {
        for status in ["draft", "active", "paused"] {
            assert_eq!(type_label(status, None), "needs a type");
            assert_eq!(type_label(status, Some("delivery")), "delivery");
        }
        for status in ["closed", "archived"] {
            assert_eq!(type_label(status, None), "—");
        }
    }
}
