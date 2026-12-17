use super::*;
impl McpInstallOptions {
    pub(in crate::adapters::cli) fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self::initial();
        let mut index = 0;
        while index < args.len() {
            match args[index].as_str() {
                "-h" | "--help" => options.help = true,
                "--dry-run" => options.dry_run = true,
                "--verify" => options.verify = true,
                "--json" => options.json = true,
                _ => {
                    options.apply(args, index)?;
                    index += 1;
                }
            }
            index += 1;
        }
        Ok(options)
    }
    fn initial() -> Self {
        Self {
            client: "codex".to_string(),
            scope: "local".to_string(),
            name: None,
            config_path: None,
            client_config_path: None,
            agent_hooks: "auto".to_string(),
            repo_root: None,
            dry_run: false,
            verify: false,
            transport: McpTransport::Auto,
            daemon_port: None,
            json: false,
            help: false,
        }
    }
}
