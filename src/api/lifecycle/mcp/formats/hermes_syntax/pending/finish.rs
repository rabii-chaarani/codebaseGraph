use super::super::{ManagedHermesEndpoint, ManagedStdioEntry};
use super::Pending;
impl Pending {
    pub(in crate::api::lifecycle::mcp::formats::hermes_syntax) fn endpoint(
        self,
        name: &str,
    ) -> Result<ManagedHermesEndpoint, String> {
        if let Some(url) = self.url {
            return Ok(ManagedHermesEndpoint::Http { url });
        }
        self.stdio(name, "command or url")
            .map(ManagedHermesEndpoint::Stdio)
    }
    pub(in crate::api::lifecycle::mcp::formats::hermes_syntax) fn stdio(
        self,
        name: &str,
        required: &str,
    ) -> Result<ManagedStdioEntry, String> {
        let command = self
            .command
            .ok_or_else(|| format!("existing Hermes MCP block is missing {required} for {name}"))?;
        if !self.args_seen {
            return Err(format!(
                "existing Hermes MCP block is missing args for {name}"
            ));
        }
        Ok(ManagedStdioEntry {
            command,
            args: self.args,
        })
    }
}
