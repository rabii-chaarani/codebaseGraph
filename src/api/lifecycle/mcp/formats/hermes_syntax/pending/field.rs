use super::*;
impl Pending {
    pub(in crate::api::lifecycle::mcp::formats::hermes_syntax) fn field(
        &mut self,
        trimmed: &str,
        http: bool,
    ) -> Result<(), String> {
        if trimmed == "args:" {
            self.args_seen = true;
        } else if let Some(value) = trimmed.strip_prefix("command: ") {
            self.command = Some(parse(value, "command")?);
        } else if let Some(value) = trimmed.strip_prefix("url: ") {
            if http {
                self.url = Some(parse(value, "url")?);
            }
        } else if let Some(value) = trimmed.strip_prefix("- ") {
            self.args.push(parse(value, "arg")?);
        }
        Ok(())
    }
}
fn parse(value: &str, kind: &str) -> Result<String, String> {
    serde_json::from_str(value).map_err(|_| format!("existing Hermes MCP {kind} is not parseable"))
}
