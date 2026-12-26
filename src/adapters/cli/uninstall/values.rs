use super::*;
use crate::adapters::required_arg;
impl UninstallOptions {
    pub(super) fn value(&mut self, args: &[String], index: usize) -> Result<(), String> {
        let flag = args[index].as_str();
        match flag {
            "--repo-root" | "--source-root" => {
                self.repo_root = Some(required_arg(args, index, "--repo-root")?.into())
            }
            "--config" => self.config = Some(required_arg(args, index, flag)?.into()),
            "--mcp-client" => self.mcp_client = required_arg(args, index, flag)?.to_string(),
            "--client-config-path" => {
                self.client_config_path = Some(required_arg(args, index, flag)?.into())
            }
            other => {
                return Err(format!(
                    "unknown uninstall option: {other}\n\n{}",
                    uninstall_help()
                ));
            }
        }
        Ok(())
    }
}
