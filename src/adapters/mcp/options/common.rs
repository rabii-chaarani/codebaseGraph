use super::*;
use crate::adapters::required_arg;
impl McpServeOptions {
    pub(super) fn parse_common_option(
        &mut self,
        args: &[String],
        index: usize,
    ) -> Result<Option<usize>, String> {
        let flag = args[index].as_str();
        let field = match flag {
            "--repo-root" => &mut self.repo_root,
            "--config" => &mut self.config,
            "--db" => &mut self.db,
            "--manifest" => &mut self.manifest,
            _ => return self.parse_refresh(args, index),
        };
        *field = Some(PathBuf::from(required_arg(args, index, flag)?));
        Ok(Some(index + 2))
    }
}
