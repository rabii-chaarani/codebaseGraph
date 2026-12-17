use crate::ci;
use crate::release_metadata::cargo_version;
use crate::release_metadata::dependency_version;
use crate::support::files_under;
use crate::workflows::check_workflows;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const CONFIRMATIONS: &[&str] = &["release-environment", "private-vulnerability-reporting"];

mod options;
#[cfg(test)]
mod tests;
mod values;
#[derive(Default)]
struct Gate {
    production: bool,
    require_conda: bool,
    source_sha: Option<String>,
    release_candidate: bool,
    confirmations: BTreeSet<String>,
}
pub(crate) fn release_gate(args: Vec<String>) -> Result<(), String> {
    let gate = options::parse(args.into_iter())?;
    if let Some(source_sha) = gate.source_sha.as_deref() {
        ci::verify_checkout(Path::new("."), source_sha)?;
    }

    let mut issues = Vec::new();
    if gate.release_candidate {
        if let Err(error) = ci::validate_release_candidate(Path::new("."), None) {
            issues.push(format!("FAIL: release-candidate-invalid: {error}."));
        }
    }
    check_security_policy(&mut issues);
    check_rust_only_files(&mut issues);
    check_cargo_metadata(&mut issues);
    check_release_version_sync(&mut issues);
    check_release_please_config(&mut issues);
    check_workflows(&mut issues);
    check_no_legacy_surfaces(&mut issues);
    if gate.require_conda {
        check_conda_recipe(&mut issues);
    }
    if gate.production {
        check_confirmations(&gate.confirmations, &mut issues);
    }
    finish(issues)
}
fn check_confirmations(confirmations: &BTreeSet<String>, issues: &mut Vec<String>) {
    for flag in CONFIRMATIONS {
        if !confirmations.contains(*flag) {
            issues.push(format!("FAIL: external-confirmation-missing: production release requires --confirm {flag}."));
        }
    }
}
fn finish(issues: Vec<String>) -> Result<(), String> {
    if issues.is_empty() {
        println!("release gate passed");
        Ok(())
    } else {
        for issue in &issues {
            eprintln!("{issue}");
        }
        Err("release gate failed".to_string())
    }
}

fn check_security_policy(issues: &mut Vec<String>) {
    let path = Path::new("SECURITY.md");
    let Ok(text) = fs::read_to_string(path) else {
        issues.push("FAIL: security-policy-missing: SECURITY.md is required.".to_string());
        return;
    };
    for required in ["Reporting a Vulnerability", "graph_query", "--allow-remote"] {
        if !text.contains(required) {
            issues.push(format!(
                "FAIL: security-policy-incomplete: SECURITY.md must mention {required:?}."
            ));
        }
    }
}

mod docs;
mod sources;
pub(crate) use docs::is_docs_helper_path;
use sources::check_rust_only_files;
fn check_cargo_metadata(issues: &mut Vec<String>) {
    let Ok(cargo) = fs::read_to_string("Cargo.toml") else {
        issues.push("FAIL: cargo-missing: root Cargo.toml is required.".to_string());
        return;
    };
    for required in [
        r#"name = "codebase-graph""#,
        r#"name = "codebase_graph""#,
        r#"name = "codebase-graph""#,
        r#"license = "MIT""#,
        r#"repository = "https://github.com/rabii-chaarani/codebaseGraph""#,
        r#"readme = "README.md""#,
    ] {
        if !cargo.contains(required) {
            issues.push(format!(
                "FAIL: cargo-metadata-incomplete: Cargo.toml must contain {required}."
            ));
        }
    }
    let wiki_manifest = Path::new("crates/k-wiki/Cargo.toml");
    match fs::read_to_string(wiki_manifest) {
        Ok(wiki) => {
            for required in [
                r#"name = "k-wiki""#,
                r#"name = "k_wiki""#,
                r#"name = "k-wiki""#,
                r#"license = "MIT""#,
            ] {
                if !wiki.contains(required) {
                    issues.push(format!(
                        "FAIL: cargo-metadata-incomplete: {} must contain {required}.",
                        wiki_manifest.display()
                    ));
                }
            }
        }
        Err(_) => issues.push(format!(
            "FAIL: cargo-missing: {} is required.",
            wiki_manifest.display()
        )),
    }
}

fn check_release_version_sync(issues: &mut Vec<String>) {
    let root = match cargo_version(Path::new("Cargo.toml")) {
        Ok(version) => version,
        Err(error) => {
            issues.push(format!(
                "FAIL: cargo-version-missing: could not read root version: {error}."
            ));
            return;
        }
    };
    let wiki = match cargo_version(Path::new("crates/k-wiki/Cargo.toml")) {
        Ok(version) => version,
        Err(error) => {
            issues.push(format!(
                "FAIL: cargo-version-missing: could not read k-wiki version: {error}."
            ));
            return;
        }
    };
    if root != wiki {
        issues.push(format!(
            "FAIL: release-version-divergence: root Cargo.toml version {root} does not match crates/k-wiki/Cargo.toml version {wiki}."
        ));
    }
    match dependency_version(Path::new("crates/k-wiki/Cargo.toml"), "codebase-graph") {
        Ok(version) if version != root => issues.push(format!(
            "FAIL: release-version-divergence: crates/k-wiki/Cargo.toml depends on codebase-graph {version} but root Cargo.toml is {root}."
        )),
        Ok(_) => {}
        Err(error) => issues.push(format!(
            "FAIL: cargo-version-missing: could not read crates/k-wiki dependency version: {error}."
        )),
    }
}

fn check_release_please_config(issues: &mut Vec<String>) {
    let Ok(text) = fs::read_to_string("release-please-config.json") else {
        issues.push(
            "FAIL: release-please-config-missing: release-please-config.json is required."
                .to_string(),
        );
        return;
    };
    let Ok(parsed) = serde_json::from_str::<Value>(&text) else {
        issues.push(
            "FAIL: release-please-config-invalid: release-please-config.json must be valid JSON."
                .to_string(),
        );
        return;
    };
    let Some(extra_files) = parsed
        .get("packages")
        .and_then(|packages| packages.get("."))
        .and_then(|root| root.get("extra-files"))
        .and_then(Value::as_array)
    else {
        issues.push(
            "FAIL: release-please-config-incomplete: root package must declare extra-files for crates/k-wiki/Cargo.toml."
                .to_string(),
        );
        return;
    };
    let required = [
        ("crates/k-wiki/Cargo.toml", "$.package.version"),
        (
            "crates/k-wiki/Cargo.toml",
            "$.dependencies['codebase-graph'].version",
        ),
    ];
    for (path, jsonpath) in required {
        let present = extra_files.iter().any(|entry| {
            entry.get("type").and_then(Value::as_str) == Some("toml")
                && entry.get("path").and_then(Value::as_str) == Some(path)
                && entry.get("jsonpath").and_then(Value::as_str) == Some(jsonpath)
        });
        if !present {
            issues.push(format!(
                "FAIL: release-please-config-incomplete: root package extra-files must include {path} with {jsonpath}."
            ));
        }
    }
}

fn check_no_legacy_surfaces(issues: &mut Vec<String>) {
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
            old_builder.as_str(),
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

fn check_conda_recipe(issues: &mut Vec<String>) {
    let Ok(recipe) = fs::read_to_string("conda-forge/recipe/meta.yaml") else {
        issues.push(
            "FAIL: conda-recipe-missing: conda-forge/recipe/meta.yaml is required.".to_string(),
        );
        return;
    };
    for placeholder in [
        "PUT_RELEASE_VERSION_HERE",
        "PUT_RELEASE_ARCHIVE_SHA256_HERE",
        "PUT_SPDX_LICENSE_ID_HERE",
    ] {
        if recipe.contains(placeholder) {
            issues.push(format!(
                "FAIL: conda-placeholder: conda recipe still contains {placeholder}."
            ));
        }
    }
    if recipe.contains(concat!("rust", "/Cargo.toml")) {
        issues.push(
            "FAIL: conda-stale-path: conda recipe must build from root Cargo.toml.".to_string(),
        );
    }
}
