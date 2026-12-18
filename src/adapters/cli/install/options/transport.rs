use super::*;
impl McpInstallOptions {
    pub(super) fn apply_transport(&mut self, args: &[String], index: usize) -> Result<(), String> {
        let flag = args[index].as_str();
        let value = || required_arg(args, index, flag);
        match flag {
            "--mcp-transport" | "--mcp-daemon-port" => Err("MCP uses stdio only. Remove --mcp-transport and --mcp-daemon-port. For legacy installations run mcp migrate --dry-run.".into()),
            "--format" | "--output-format" => self.apply_format(value()?),
            other => Err(format!("unknown mcp install option: {other}\n\n{}",mcp_install_help())),
        }
    }
}
