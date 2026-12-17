mod args;
mod ci;
mod graph_smoke;
mod macos;
mod native_artifacts;
mod native_capture;
mod native_package;
mod native_target;
mod native_tests;
mod release;
mod release_metadata;
mod repo_checks;
mod support;
mod wiki_smoke;
mod workflows;

#[cfg(test)]
#[path = "macos/tests/installer.rs"]
mod macos_installer_tests;
#[cfg(test)]
#[path = "tests/entrypoint.rs"]
mod tests;

use crate::args::parse_options;
use crate::args::required_option;
use crate::args::validate_commit_sha;
use crate::graph_smoke::smoke_artifact;
use crate::native_artifacts::native_artifact;
use crate::native_artifacts::validate_native_artifacts;
use crate::release_metadata::validate_crate_size;
use crate::release_metadata::verify_crate_size;
use crate::release_metadata::verify_release_version;
use crate::repo_checks::release_gate;
use crate::support::copy_file;
use crate::support::sha256_file;
use crate::support::unique_temp_dir;
use crate::wiki_smoke::smoke_wiki_artifact;
use crate::workflows::check_workflows_command;
use std::env;
use std::path::Path;

#[cfg(all(test, unix))]
use crate::native_target::NATIVE_TARGETS;
#[cfg(test)]
use crate::release_metadata::cargo_version;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("ci-mode") => ci::run_ci_mode(args.collect()),
        Some("release-gate") => release_gate(args.collect()),
        Some("check-workflows") => check_workflows_command(),
        Some("release-metadata") => release::metadata_command(args.collect()),
        Some("release-package-preflight") => release::package_preflight_command(args.collect()),
        Some("native-test") => native_tests::run(args.collect()),
        Some("native-artifact") => native_artifact(args.collect()),
        Some("validate-native-artifacts") => validate_native_artifacts(args.collect()),
        Some("smoke-artifact") => {
            let executable = args
                .next()
                .ok_or_else(|| "smoke-artifact requires a binary path".to_string())?;
            smoke_artifact(Path::new(&executable))
        }
        Some("smoke-wiki-artifact") => {
            let executable = args
                .next()
                .ok_or_else(|| "smoke-wiki-artifact requires a binary path".to_string())?;
            smoke_wiki_artifact(Path::new(&executable))
        }
        Some("verify-release-version") => {
            let tag = args
                .next()
                .ok_or_else(|| "verify-release-version requires a vX.Y.Z tag".to_string())?;
            verify_release_version(&tag)
        }
        Some("verify-crate-size") => {
            let archive = args
                .next()
                .ok_or_else(|| "verify-crate-size requires a .crate path".to_string())?;
            verify_crate_size(Path::new(&archive))
        }
        Some(command) => Err(format!("unknown xtask command: {command}")),
        None => Err(
            "usage: cargo run -p xtask -- <ci-mode|release-gate|release-metadata|release-package-preflight|check-workflows|native-test|native-artifact|validate-native-artifacts|smoke-artifact|smoke-wiki-artifact|verify-release-version|verify-crate-size>"
                .to_string(),
        ),
    }
}
