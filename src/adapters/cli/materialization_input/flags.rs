use super::*;
impl MaterializeOptions {
    pub(super) fn flag(&mut self, name: &str) -> bool {
        match name {
            "-h" | "--help" => self.help = true,
            "--no-fts" => self.include_fts = false,
            "--no-git" => self.use_git = false,
            "--git-diff" => self.git_diff = true,
            "--single-thread" => self.parallel = false,
            "--parallel" => self.parallel = true,
            "--progress" => self.progress = true,
            "--json" => self.json_output = true,
            _ => return false,
        }
        true
    }
}
