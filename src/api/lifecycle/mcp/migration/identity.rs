use super::*;
use sha2::{Digest, Sha256};
pub(super) struct Legacy {
    pub(super) state_dir: PathBuf,
    pub(super) id: String,
    pub(super) url: String,
}
pub(super) fn check(root: &Path, config: &Value, http: &Value) -> Result<Legacy, String> {
    let declared = config["repo_root"]
        .as_str()
        .ok_or("Missing repository root")?;
    let fingerprint = format!("{:x}", Sha256::digest(root.to_string_lossy().as_bytes()));
    let id = format!("io.codebasegraph.mcp.{}", &fingerprint[..16]);
    if config["schema_version"] != 3
        || fs::canonicalize(declared).map_err(error)? != root
        || http["service_id"] != id
        || http["transport_version"] != "streamable-http-v1"
    {
        return Err("Legacy MCP ownership could not be verified".into());
    }
    let url = http["url"].as_str().ok_or("Missing legacy MCP URL")?;
    let port = url
        .strip_prefix("http://127.0.0.1:")
        .and_then(|s| s.strip_suffix("/mcp"))
        .and_then(|s| s.parse::<std::num::NonZeroU16>().ok())
        .ok_or("Invalid legacy loopback endpoint")?;
    if url != format!("http://127.0.0.1:{port}/mcp") {
        return Err("Noncanonical legacy URL".into());
    }
    Ok(Legacy {
        state_dir: state_dir(root, config)?,
        id,
        url: url.into(),
    })
}

fn state_dir(root: &Path, config: &Value) -> Result<PathBuf, String> {
    let default = root.join(".codebaseGraph");
    match config.get("state_dir") {
        None | Some(Value::Null) => Ok(default),
        Some(Value::String(path)) => crate::api::context::resolve_identity_path(
            Path::new(path),
            Some(&default.join("config.json")),
        ),
        _ => Err("Invalid state_dir".into()),
    }
}
