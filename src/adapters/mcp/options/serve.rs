use super::*;
use crate::api::RepoSelector;
impl McpServeOptions {
    pub(crate) fn parse(args: &[String], help: &str) -> Result<Self, String> {
        let mut options = Self::default();
        let mut index = 0;
        while index < args.len() {
            if let Some(next) = options.parse_common_option(args, index)? {
                index = next;
            } else {
                return Err(format!(
                    "unknown mcp start option: {}\n\n{help}",
                    args[index]
                ));
            }
        }
        Ok(options)
    }
}
impl McpServeOptions {
    pub(in crate::adapters) fn repo_selector(&self) -> RepoSelector {
        RepoSelector {
            repo_root: self.repo_root.clone(),
            config_path: self.config.clone(),
            db_path: self.db.clone(),
            manifest_path: self.manifest.clone(),
        }
    }
}
