use super::*;
impl McpInstallOptions {
    pub(super) fn apply_client(&mut self, args: &[String], index: usize) -> Result<(), String> {
        let flag = args[index].as_str();
        let value = || required_arg(args, index, flag);
        match flag {
            "--client" => self.client = value()?.to_string(),
            "--scope" => self.scope = value()?.to_string(),
            "--name" => self.name = Some(value()?.to_string()),
            "--agent-hooks" => self.agent_hooks = values::hooks(value()?)?,
            _ => return self.apply_transport(flag, value),
        }
        Ok(())
    }
}
