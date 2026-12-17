mod tooling;
use super::{files_under, is_docs_helper_path, Path};
fn has_generated_component(path: &Path) -> bool {
    path.components().any(|component| {
        matches!(
            component,
            std::path::Component::Normal(name)
                if matches!(name.to_str(), Some(".git" | "target" | ".codebaseGraph" | ".kwiki"))
        )
    })
}

pub(super) fn check_rust_only_files(issues: &mut Vec<String>) {
    tooling::check_tooling(issues);
    for path in files_under(Path::new(".")) {
        let relative = path.strip_prefix(".").unwrap_or(&path);
        if has_generated_component(relative) {
            continue;
        }
        if path.extension().is_some_and(|extension| extension == "py") {
            let text_path = relative.to_string_lossy();
            match is_docs_helper_path(Path::new("."), &path) {
                Ok(true) => {}
                Ok(false) => issues.push(format!(
                    "FAIL: python-file-present: {} must not be maintained source.",
                    text_path
                )),
                Err(error) => {
                    issues.push(format!("FAIL: docs-python-exception-unavailable: {error}."))
                }
            }
        }
    }
}
