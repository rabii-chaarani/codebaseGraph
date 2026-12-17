use super::*;
impl McpInstallOptions {
    pub(super) fn apply(&mut self, args: &[String], index: usize) -> Result<(), String> {
        let flag = args[index].as_str();
        let path = match flag {
            "--repo-root" => &mut self.repo_root,
            "--config-path" => &mut self.config_path,
            "--client-config-path" => &mut self.client_config_path,
            _ => return self.apply_client(args, index),
        };
        *path = Some(required_arg(args, index, flag)?.into());
        Ok(())
    }
}
