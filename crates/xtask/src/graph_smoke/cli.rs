use super::*;
pub(super) fn check(executable: &Path, temp: &Path) -> Result<(), String> {
    run_checked_in(executable, ["--help"], temp)?;
    let schema = run_capture_in(executable, ["schema", "--json"], temp)?;
    serde_json::from_slice::<Value>(&schema.stdout)
        .map_err(|error| format!("schema did not emit JSON: {error}"))?;

    let sample = temp.join("sample");
    let root = sample.to_str().ok_or("invalid temp path")?;
    install(executable, temp, root)?;
    run_checked_in(executable, ["build", "--repo-root", root, "--json"], temp)?;
    run_checked_in(
        executable,
        ["check-health", "--repo-root", root, "--json"],
        temp,
    )?;
    let search = run_capture_in(
        executable,
        ["codebase-search", "helper", "--repo-root", root, "--json"],
        temp,
    )?;
    verify_results(&search.stdout)?;
    reject_retired_layer(executable, temp, root)
}
fn reject_retired_layer(executable: &Path, temp: &Path, root: &str) -> Result<(), String> {
    let rejected = crate::support::smoke_command(executable, temp)?
        .args([
            "codebase-search",
            "helper",
            "--repo-root",
            root,
            "--layer",
            "semantic",
        ])
        .current_dir(temp)
        .output()
        .map_err(|e| e.to_string())?;
    if rejected.status.code().is_none_or(|code| code == 0) {
        return Err("expected a clean rejection of retired semantic search".into());
    }
    Ok(())
}

pub(super) fn verify_results(stdout: &[u8]) -> Result<(), String> {
    let search: Value = serde_json::from_slice(stdout).map_err(|error| error.to_string())?;
    if !search["nodes"].as_array().is_some_and(|nodes| {
        nodes
            .iter()
            .any(|node| node["id"]["path"] == "service.py" && node["preview"] == "helper")
    }) {
        return Err("installed syntax search did not find helper in service.py".into());
    }
    Ok(())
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
