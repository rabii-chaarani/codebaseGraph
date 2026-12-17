use super::*;
impl SetupOptions {
    pub(super) fn apply_mcp(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        let value = || args.get(index + 1);
        match args[index].as_str() {
            "--mcp-transport" => {
                self.mcp_transport =
                    McpTransport::parse(value().ok_or("--mcp-transport requires a value")?)?
            }
            "--mcp-daemon-port" => {
                self.mcp_daemon_port =
                    Some(port(value().ok_or("--mcp-daemon-port requires a port")?)?)
            }
            _ => return self.register(args, index),
        }
        Ok(true)
    }
}
pub(super) fn port(value: &str) -> Result<u16, String> {
    let port = value
        .parse::<u16>()
        .map_err(|_| "--mcp-daemon-port must be between 1 and 65535".to_string())?;
    if port == 0 {
        return Err("--mcp-daemon-port must be between 1 and 65535".to_string());
    }
    Ok(port)
}
