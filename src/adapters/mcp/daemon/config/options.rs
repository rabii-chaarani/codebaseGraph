use super::*;
impl McpDaemonOptions {
    pub(crate) fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self {
            repo_root: None,
            config: None,
            port: None,
        };
        let mut index = 0;
        while index < args.len() {
            match args[index].as_str() {
                "--repo-root" => {
                    options.repo_root = Some(PathBuf::from(required(args, index, "--repo-root")?))
                }
                "--config" => {
                    options.config = Some(PathBuf::from(required(args, index, "--config")?))
                }
                "--port" => options.port = Some(parse_port(required(args, index, "--port")?)?),
                other => return Err(format!("unknown mcp daemon option: {other}")),
            }
            index += 2;
        }
        Ok(options)
    }
}
