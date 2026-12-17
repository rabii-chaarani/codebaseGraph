use super::*;
pub(super) fn check(executable: &Path, temp: &Path) -> Result<(), String> {
    run_checked_in(executable, ["--help"], temp)?;
    let schema = run_capture_in(executable, ["schema", "--json"], temp)?;
    serde_json::from_slice::<Value>(&schema.stdout)
        .map_err(|error| format!("schema did not emit JSON: {error}"))?;

    let sample = temp.join("sample");
    let root = sample.to_str().ok_or("invalid temp path")?;
    install(executable, temp, root)?;
    run_checked_in(
        executable,
        ["check-health", "--repo-root", root, "--json"],
        temp,
    )?;
    run_checked_in(
        executable,
        [
            "codebase-search",
            "helper",
            "--repo-root",
            root,
            "--no-refresh",
        ],
        temp,
    )
}

fn install(executable: &Path, temp: &Path, root: &str) -> Result<(), String> {
    let install = [
        "install",
        "--repo-root",
        root,
        "--mcp-client",
        "none",
        "--instructions-target",
        "skip",
    ];
    run_checked_in(
        executable,
        install.into_iter().chain(["--dry-run", "--json"]),
        temp,
    )?;
    run_checked_in(executable, install.into_iter().chain(["--json"]), temp)
}
