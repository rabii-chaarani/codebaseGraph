use super::*;
impl MaterializeOptions {
    pub(super) fn flag(&mut self, name: &str) -> bool {
        match name {
            "-h" | "--help" => self.help = true,
            "--no-fts" => self.input.include_fts = false,
            "--no-git" => self.input.use_git = false,
            "--git-diff" => self.input.git_diff = true,
            "--single-thread" => self.input.parallel = false,
            "--parallel" => self.input.parallel = true,
            "--progress" => self.input.progress = true,
            "--json" => self.json_output = true,
            _ => return false,
        }
        true
    }
}
