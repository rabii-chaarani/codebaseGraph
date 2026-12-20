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
    security::check_security_policy(&mut issues);
    check_rust_only_files(&mut issues);
    lock_boundary::check(&mut issues);
    metadata::check_cargo_metadata(&mut issues);
    versions::check_release_version_sync(&mut issues);
    release_config::check_release_please_config(&mut issues);
    check_workflows(&mut issues);
    legacy::check_no_legacy_surfaces(&mut issues);
    if gate.require_conda {
        conda::check_conda_recipe(&mut issues);
    }
    if gate.production {
        outcome::check_confirmations(&gate.confirmations, &mut issues);
    }
    outcome::finish(issues)
}
mod docs;
mod lock_boundary;
mod sources;
pub(crate) use docs::is_docs_helper_path;
use sources::check_rust_only_files;
mod conda;
mod legacy;
mod metadata;
mod outcome;
mod release_config;
mod security;
mod versions;
