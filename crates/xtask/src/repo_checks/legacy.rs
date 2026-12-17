use super::*;

pub(super) fn check_no_legacy_surfaces(issues: &mut Vec<String>) {
    let old_crate_name = ["codebase", "graph", "native"].join("_");
    let old_builder = format!("{old_crate_name}_graph_builder");
    let old_workspace_crate = ["rust", "crates", &old_crate_name, "Cargo.toml"].join("/");
    for forbidden in [
        concat!("src/", "legacy", "_cli.rs"),
        "src/ffi.rs",
        &format!("src/bin/{old_builder}.rs"),
        concat!("rust", "/Cargo.toml"),
        &old_workspace_crate,
    ] {
        if Path::new(forbidden).exists() {
            issues.push(format!(
                "FAIL: legacy-surface-present: {forbidden} must not exist."
            ));
        }
    }
    check_tokens(&old_builder, issues)
}
fn check_tokens(old_builder: &str, issues: &mut Vec<String>) {
    for path in [
        "Cargo.toml",
        "src/lib.rs",
        "src/adapters/cli/mod.rs",
        "src/ladybug_writer.rs",
    ] {
        let text = fs::read_to_string(path).unwrap_or_default();
        let forbidden_tokens = [
            concat!("py", "o3"),
            concat!("python", "-extension"),
            concat!("cdy", "lib"),
            concat!("legacy", "-protocol"),
            concat!("legacy", "_cli"),
            old_builder,
        ];
        for forbidden in forbidden_tokens {
            if text.contains(forbidden) {
                issues.push(format!(
                    "FAIL: legacy-token-present: {path} contains {forbidden}."
                ));
            }
        }
    }
}
