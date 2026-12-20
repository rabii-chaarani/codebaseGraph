use super::*;
impl GraphSearchOptions {
    pub(super) fn apply_limit(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        let name = args[index].as_str();
        let number = || parse_usize_arg(args, index, name);
        match name {
            "--limit" => self.request.limit = number()?,
            "--context-limit" => self.request.context_limit = number()?,
            "--budget" => self.request.budget = number()?,
            "--max-depth" => self.request.max_depth = Some(number()?),
            _ => return paths::consume(&mut self.request.repo, args, index, "value"),
        }
        Ok(true)
    }
}
