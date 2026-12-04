use crate::native_target::NativeTarget;
use serde_json::Value;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::BufRead;
use std::io::BufReader;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;

pub(crate) fn native_test_capture_command(target: NativeTarget) -> Vec<&'static str> {
    let mut args = native_test_command(target);
    args.extend(["--no-run", "--message-format=json-render-diagnostics"]);
    args
}

pub(crate) fn record_native_test_cli_artifact(
    message: &Value,
    manifest: &Path,
    candidates: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    if message["reason"] != "compiler-artifact"
        || message["target"]["name"] != "codebase-graph"
        || message["profile"]["test"] != false
        || !message["target"]["kind"]
            .as_array()
            .is_some_and(|kinds| kinds.iter().any(|kind| kind == "bin"))
    {
        return Ok(());
    }
    let actual_manifest = message["manifest_path"]
        .as_str()
        .ok_or("native-test CLI artifact has no source manifest")?;
    if fs::canonicalize(actual_manifest).map_err(|error| error.to_string())? != manifest {
        return Ok(());
    }
    let executable = message["executable"]
        .as_str()
        .ok_or("native-test normal CLI artifact has no executable")?;
    let executable = fs::canonicalize(executable).map_err(|error| error.to_string())?;
    if !executable.is_file() {
        return Err("native-test CLI artifact is not a file".into());
    }
    candidates.insert(executable);
    Ok(())
}

pub(crate) fn unique_native_test_cli(candidates: BTreeSet<PathBuf>) -> Result<PathBuf, String> {
    if candidates.len() != 1 {
        return Err(format!(
            "expected one source-bound normal codebase-graph CLI compiler artifact, got {}",
            candidates.len()
        ));
    }
    Ok(candidates
        .into_iter()
        .next()
        .expect("one captured executable"))
}

pub(crate) fn capture_native_test_cli(target: NativeTarget) -> Result<PathBuf, String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let manifest = fs::canonicalize(manifest).map_err(|error| error.to_string())?;
    let mut child = Command::new("cargo")
        .args(native_test_capture_command(target))
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|error| format!("failed to capture native-test CLI: {error}"))?;
    let stdout = child.stdout.take().expect("capture stdout was piped");
    let mut candidates = BTreeSet::new();
    let mut failure = None;
    for line in BufReader::new(stdout).lines() {
        let line = match line {
            Ok(line) => line,
            Err(error) => {
                failure = Some(error.to_string());
                break;
            }
        };
        match serde_json::from_str::<Value>(&line) {
            Ok(message) => {
                if let Some(rendered) = message["message"]["rendered"].as_str() {
                    eprint!("{rendered}");
                }
                if let Err(error) =
                    record_native_test_cli_artifact(&message, &manifest, &mut candidates)
                {
                    failure.get_or_insert(error);
                }
            }
            Err(error) => {
                failure.get_or_insert(format!("invalid native-test compiler message: {error}"));
            }
        }
    }
    let status = child.wait().map_err(|error| error.to_string())?;
    if !status.success() {
        return Err(format!(
            "native-test artifact capture failed with status {status}"
        ));
    }
    if let Some(error) = failure {
        return Err(error);
    }
    unique_native_test_cli(candidates)
}

pub(crate) fn native_test_command(target: NativeTarget) -> Vec<&'static str> {
    let mut args = vec![
        "test",
        "--workspace",
        "--locked",
        "--profile",
        "native-tests",
    ];
    if target.uses_windows_extensions() {
        // Keep optimized fault-test binaries separate from shipped artifacts.
        args.extend([
            "--features",
            "codebase-graph/bundled-windows-extensions,k-wiki/bundled-windows-extensions",
        ]);
    }
    args
}
