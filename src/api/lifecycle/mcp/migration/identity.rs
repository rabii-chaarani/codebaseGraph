use super::*;
use sha2::{Digest, Sha256};
pub(super) struct Legacy {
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
        id,
        url: url.into(),
    })
}
