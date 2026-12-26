mod endpoint;
use super::*;
use sha2::{Digest, Sha256};
pub(super) struct Legacy {
    pub(super) fingerprint: String,
    pub(super) state_dir: PathBuf,
    pub(super) id: String,
    pub(super) url: String,
    pub(super) port: u16,
}
pub(super) fn check(root: &Path, config: &Value, http: &Value) -> Result<Legacy, String> {
    let declared = config["repo_root"]
        .as_str()
        .ok_or("Missing repository root")?;
    let fingerprint = format!("{:x}", Sha256::digest(root.to_string_lossy().as_bytes()));
    let id = format!("io.codebasegraph.mcp.{}", &fingerprint[..16]);
    if config["schema_version"] != 3
        || fs::canonicalize(root.join(".codebaseGraph").join(declared)).map_err(error)? != root
        || http["service_id"] != id
        || http["transport_version"] != "streamable-http-v1"
    {
        return Err("Legacy MCP ownership could not be verified".into());
    }
    let (url, port) = endpoint::url(http)?;
    Ok(Legacy {
        fingerprint,
        state_dir: state_dir(root, config)?,
        id,
        url: url.into(),
        port,
    })
}

mod directory;
use directory::state_dir;
