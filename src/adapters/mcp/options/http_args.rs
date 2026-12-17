use super::*;
impl McpHttpOptions {
    pub(super) fn parse_http(
        &mut self,
        args: &[String],
        index: usize,
        help: &str,
    ) -> Result<usize, String> {
        let flag = args[index].as_str();
        let value = || required_arg(args, index, flag);
        match flag {
            "--host" => self.host = value()?.to_string(),
            "--port" => self.port = http_values::port(value()?)?,
            "--path" => self.endpoint_path = http_values::endpoint(value()?)?,
            _ => return self.parse_access(args, index, help),
        }
        Ok(index + 2)
    }
}
