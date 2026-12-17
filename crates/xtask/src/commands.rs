mod checks;
use crate::native_artifacts::{native_artifact, validate_native_artifacts};
use crate::repo_checks::release_gate;
use crate::{ci, native_tests, release};

const USAGE:&str="usage: cargo run -p xtask -- <ci-mode|release-gate|release-metadata|release-package-preflight|check-workflows|native-test|native-artifact|validate-native-artifacts|smoke-artifact|smoke-wiki-artifact|verify-release-version|verify-crate-size>";

pub(crate) fn run(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let command = args.next().ok_or_else(|| USAGE.to_string())?;
    match command.as_str() {
        "ci-mode" => ci::run_ci_mode(args.collect()),
        "release-gate" => release_gate(args.collect()),
        "release-metadata" => release::metadata_command(args.collect()),
        "release-package-preflight" => release::package_preflight_command(args.collect()),
        "native-test" => native_tests::run(args.collect()),
        "native-artifact" => native_artifact(args.collect()),
        "validate-native-artifacts" => validate_native_artifacts(args.collect()),
        other => checks::run(other, args),
    }
}
