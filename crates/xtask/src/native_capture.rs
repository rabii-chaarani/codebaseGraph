mod selection;
pub(crate) use selection::unique_native_test_cli;
mod artifact;
mod messages;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use artifact::record_native_test_cli_artifact;
use std::{
    fs,
    io::BufReader,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub(crate) fn native_test_capture_command() -> Vec<&'static str> {
    let mut args = native_test_command();
    args.extend(["--no-run", "--message-format=json-render-diagnostics"]);
    args
}

pub(crate) fn capture_native_test_cli() -> Result<PathBuf, String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let manifest = fs::canonicalize(manifest).map_err(|error| error.to_string())?;
    let mut child = Command::new("cargo")
        .args(native_test_capture_command())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|error| format!("failed to capture native-test CLI: {error}"))?;
    let stdout = child.stdout.take().expect("capture stdout was piped");
    let candidates = messages::collect(BufReader::new(stdout), &manifest);
    let status = child.wait().map_err(|error| error.to_string())?;
    if !status.success() {
        return Err(format!(
            "native-test artifact capture failed with status {status}"
        ));
    }
    unique_native_test_cli(candidates?)
}

pub(crate) fn native_test_command() -> Vec<&'static str> {
    vec![
        "test",
        "--workspace",
        "--locked",
        "--profile",
        "native-tests",
    ]
}
