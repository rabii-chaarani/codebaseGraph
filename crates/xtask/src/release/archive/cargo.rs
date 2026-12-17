use std::{
    path::Path,
    process::{Command, Output},
};

pub(super) fn run(
    cargo_executable: &Path,
    source_dir: &Path,
    target_dir: &Path,
    registry: bool,
) -> Result<Output, String> {
    let mut cargo = Command::new(cargo_executable);
    if registry {
        cargo.args(["package", "--locked"]);
    } else {
        cargo.args(["publish", "--dry-run", "--locked"]);
    }
    cargo
        .arg("--target-dir")
        .arg(target_dir)
        .current_dir(source_dir);
    let output = cargo
        .output()
        .map_err(|error| format!("could not run Cargo package preflight: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "Cargo package preflight failed with status {}\nstdout:\n{}\nstderr:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(output)
}
