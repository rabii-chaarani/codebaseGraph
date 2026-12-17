use super::*;

pub(super) fn list_tests(
    args: &[String],
    extra: &[&str],
    executable: &Path,
) -> Result<Vec<u8>, String> {
    let mut command = Command::new("cargo");
    command.args(args);
    if !args.iter().any(|a| a == "--") {
        command.arg("--");
    }
    let listing = command
        .args(extra)
        .env("CARGO_BIN_EXE_codebase-graph", executable)
        .output()
        .map_err(|e| e.to_string())?;
    if !listing.status.success() {
        return Err(format!(
            "native test listing failed: {}",
            String::from_utf8_lossy(&listing.stderr)
        ));
    }
    Ok(listing.stdout)
}

pub(super) fn record(
    index: &str,
    args: &[String],
    executable: &Path,
    output: &Path,
) -> Result<Vec<u8>, String> {
    let listed = list_tests(args, &["--list"], executable)?;
    fs::write(output.join(format!("{index}-inventory.txt")), &listed).map_err(|e| e.to_string())?;
    fs::write(
        output.join(format!("{index}-ignored.txt")),
        list_tests(args, &["--list", "--ignored"], executable)?,
    )
    .map_err(|e| e.to_string())?;
    Ok(listed)
}
