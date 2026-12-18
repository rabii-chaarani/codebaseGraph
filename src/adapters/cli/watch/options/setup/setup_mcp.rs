use super::*;
impl SetupOptions {
    pub(super) fn apply_mcp(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        match args[index].as_str() {
 "--mcp-transport" | "--mcp-daemon-port" => Err("MCP uses stdio only. Remove --mcp-transport and --mcp-daemon-port. For legacy installations run mcp migrate --dry-run.".into()),
 _ => self.register(args,index),
}
    }
}
