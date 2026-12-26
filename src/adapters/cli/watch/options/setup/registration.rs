use super::*;
impl SetupOptions {
    pub(super) fn register(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        let value = || args.get(index + 1);
        match args[index].as_str() {
            "--mcp-client" => {
                self.mcp_client = value().ok_or("--mcp-client requires a client id")?.clone()
            }
            "--mcp-config-path" => {
                self.mcp_config_path =
                    Some(value().ok_or("--mcp-config-path requires a path")?.into())
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
