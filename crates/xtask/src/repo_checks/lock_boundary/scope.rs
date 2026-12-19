use std::path::Path;

pub(in crate::repo_checks) fn shared(path: &Path) -> bool {
    let base = path.strip_prefix("src/storage").unwrap_or(path);
    let roots = [
        "direct/read",
        "locks/lease",
        "locks/fixed/locked",
        "containment/lifecycle",
    ];
    base.extension().is_some_and(|ext| ext == "rs")
        && !base
            .iter()
            .any(|part| part == "tests" || part == "tests.rs")
        && !base.ends_with("coordination/read/platform.rs")
        && !base.ends_with("coordination/read/verify.rs")
        && roots
            .iter()
            .any(|root| base.starts_with(root) || base == Path::new(root).with_extension("rs"))
}
