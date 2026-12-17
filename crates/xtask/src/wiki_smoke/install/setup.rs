use super::*;
pub(super) fn prepare(
    current_dir: &Path,
    codex_home: &Path,
    empty_path: &Path,
) -> Result<(), String> {
    let legacy_repo = current_dir.join("StructuralFactory");
    let legacy_bundle = legacy_repo.join("knowledge");
    fs::create_dir_all(codex_home).map_err(|error| error.to_string())?;
    fs::create_dir_all(empty_path).map_err(|error| error.to_string())?;
    fs::create_dir_all(&legacy_bundle).map_err(|error| error.to_string())?;
    fs::write(
        legacy_bundle.join("index.md"),
        "---\nokf_version: \"0.1\"\ntitle: Legacy Knowledge\n---\n# Legacy Knowledge\n",
    )
    .map_err(|error| error.to_string())?;
    let legacy_bundle = legacy_bundle
        .canonicalize()
        .map_err(|error| format!("failed to canonicalize legacy bundle: {error}"))?;
    fs::write(
        codex_home.join("config.toml"),
        format!(
            "model = \"preserved\"\n\n[mcp_servers.k_wiki]\ncommand = \"legacy-k-wiki\"\nargs = [\"mcp\", {}]\nstartup_timeout_sec = 60\n",
            serde_json::to_string(legacy_bundle.to_string_lossy().as_ref())
                .map_err(|error| error.to_string())?,
        ),
    )
    .map_err(|error| error.to_string())
}
