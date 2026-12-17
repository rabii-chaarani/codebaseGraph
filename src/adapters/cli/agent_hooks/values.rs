use super::*;
use crate::adapters::required_arg as required;
impl AgentHooksOptions {
    pub(super) fn consume(
        &mut self,
        args: &[String],
        index: usize,
        command: &str,
    ) -> Result<(), String> {
        let flag = args[index].as_str();
        match flag {
            "--client" => self.client = required(args, index, flag)?.to_string(),
            "--repo-root" => self.repo_root = Some(required(args, index, flag)?.into()),
            "--config" | "--config-path" => {
                self.config = Some(required(args, index, "--config")?.into())
            }
            "--managed-id" => self.managed_id = required(args, index, flag)?.to_string(),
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
