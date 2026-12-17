use super::*;
impl McpHttpOptions {
    pub(super) fn parse_access(
        &mut self,
        args: &[String],
        index: usize,
        help: &str,
    ) -> Result<usize, String> {
        let flag = args[index].as_str();
        if flag == "--allow-remote" {
            self.allow_remote = true;
            return Ok(index + 1);
        }
        let value = || required_arg(args, index, flag);
        match flag {
            "--auth-token" => self.auth_token = Some(value()?.to_string()),
            "--auth-token-env" => self.auth_token = Some(http_values::token(value()?)?),
            other => {
                return Err(format!("unknown mcp http option: {other}\n\n{help}"));
            }
        }
        Ok(index + 2)
    }
}
