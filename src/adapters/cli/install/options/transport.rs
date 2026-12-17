use super::*;
impl McpInstallOptions {
    pub(super) fn apply_transport(&mut self, args: &[String], index: usize) -> Result<(), String> {
        let flag = args[index].as_str();
        let value = || required_arg(args, index, flag);
        match flag {
            "--mcp-transport" => self.transport = McpTransport::parse(value()?)?,
            "--mcp-daemon-port" => self.daemon_port = Some(values::port(value()?)?),
            "--format" | "--output-format" => return self.apply_format(value()?),
            other => {
                return Err(format!(
                    "unknown mcp install option: {other}\n\n{}",
                    mcp_install_help()
                ))
            }
        }
        Ok(())
    }
}
