mod flags;
mod registration;
mod selection;
mod setup_mcp;
mod targets;
use super::*;
use crate::adapters::cli::format::setup_help;
impl SetupOptions {
    pub(in crate::adapters::cli) fn parse(args: &[String]) -> Result<Self, String> {
        Self::parse_with_help(args, "install", setup_help())
    }

    pub(in crate::adapters::cli) fn parse_with_help(
        args: &[String],
        command_name: &str,
        help: &str,
    ) -> Result<Self, String> {
        let mut options = Self::initial();
        let mut index = 0;
        while index < args.len() {
            let flag = args[index].as_str();
            if options.flag(flag) {
                index += 1;
                continue;
            }
            if !options.apply(args, index)? {
                return Err(format!("unknown {command_name} option: {flag}\n\n{help}"));
            }
            index += 2;
        }
        Ok(options)
    }
    fn initial() -> Self {
        Self {
            repo_root: None,
            mode: String::new(),
            include_fts: true,
            mcp_client: "codex".to_string(),
            agent_hooks: "auto".to_string(),
            mcp_config_path: None,
            skip_mcp_config: false,
            dry_run: false,
            instructions_target: "auto".to_string(),
            help: false,
        }
    }
}
