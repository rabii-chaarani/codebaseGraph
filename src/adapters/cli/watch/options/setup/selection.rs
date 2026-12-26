use super::*;
impl SetupOptions {
    pub(super) fn apply(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        match args[index].as_str() {
            "--repo-root" | "--source-root" => {
                self.repo_root = Some(
                    args.get(index + 1)
                        .ok_or("--repo-root requires a path")?
                        .into(),
                )
            }
            "--mode" => {
                self.mode = args
                    .get(index + 1)
                    .ok_or("--mode requires a value")?
                    .clone()
            }
            "--agent-hooks" => self.agent_hooks = targets::hooks(args, index)?,
            "--instructions-target" => {
                self.instructions_target = targets::instructions(args, index)?
            }
            _ => return self.apply_mcp(args, index),
        }
        Ok(true)
    }
}
