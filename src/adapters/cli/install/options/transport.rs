use super::*;
impl McpInstallOptions {
    pub(super) fn apply_transport<'a>(
        &mut self,
        flag: &str,
        value: impl FnOnce() -> Result<&'a str, String>,
    ) -> Result<(), String> {
        match flag {
            "--mcp-transport" | "--mcp-daemon-port" => Err("MCP uses stdio only. Remove --mcp-transport and --mcp-daemon-port. For legacy installations run mcp migrate --dry-run.".into()),
            "--format" | "--output-format" => self.apply_format(value()?),
            other => Err(format!("unknown mcp install option: {other}\n\n{}",mcp_install_help())),
        }
    }
}
