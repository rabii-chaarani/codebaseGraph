use super::*;
impl AgentHooksOptions {
    pub(super) fn parse(args: &[String], command: &str) -> Result<Self, String> {
        let mut options = Self {
            client: "all".to_string(),
            repo_root: None,
            config: None,
            dry_run: false,
            verify: false,
            managed_id: MANAGED_ID.to_string(),
            help: false,
        };
        let mut remaining = args;
        while let Some((flag, rest)) = remaining.split_first() {
            match flag.as_str() {
                "-h" | "--help" => options.help = true,
                "--dry-run" => options.dry_run = true,
                "--verify" => options.verify = true,
                "--json" => {}
                _ => {
                    options.consume(remaining, command)?;
                    remaining = &rest[1..];
                    continue;
                }
            }
            remaining = rest;
        }
        Ok(options)
    }
}
