use super::*;
impl McpHttpOptions {
    pub(crate) fn parse(args: &[String], help: &str) -> Result<Self, String> {
        let mut options = Self {
            serve: McpServeOptions::default(),
            host: "127.0.0.1".to_string(),
            port: 8765,
            endpoint_path: "/mcp".to_string(),
            allow_remote: false,
            auth_token: None,
        };
        let mut index = 0;
        while index < args.len() {
            if let Some(next) = options.serve.parse_common_option(args, index)? {
                index = next;
                continue;
            }
            index = options.parse_http(args, index, help)?;
        }
        options.validate()?;
        Ok(options)
    }
}
