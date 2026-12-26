use super::*;
use crate::adapters::required_arg as required;
impl AgentHooksOptions {
    pub(super) fn consume(&mut self, args: &[String], command: &str) -> Result<(), String> {
        let flag = args[0].as_str();
        match flag {
            "--client" => self.client = required(args, 0, flag)?.to_string(),
            "--repo-root" => self.repo_root = Some(required(args, 0, flag)?.into()),
            "--config" | "--config-path" => {
                self.config = Some(required(args, 0, "--config")?.into())
            }
            "--managed-id" => self.managed_id = required(args, 0, flag)?.to_string(),
            other => {
                return Err(format!(
                    "unknown agent-hooks {command} option: {other}\n\n{}",
                    agent_hooks_help()
                ));
            }
        }
        Ok(())
    }
}
