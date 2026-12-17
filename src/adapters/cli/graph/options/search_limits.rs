use super::*;
impl GraphSearchOptions {
    pub(super) fn apply_limit(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        let name = args[index].as_str();
        let number = || parse_usize_arg(args, index, name);
        match name {
            "--limit" => self.limit = number()?,
            "--context-limit" => self.context_limit = number()?,
            "--budget" => self.budget = number()?,
            "--max-depth" => self.max_depth = Some(number()?),
            _ => return self.apply_path(args, index),
        }
        Ok(true)
    }
}
