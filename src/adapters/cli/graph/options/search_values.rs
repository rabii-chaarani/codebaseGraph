use super::*;
impl GraphSearchOptions {
    pub(super) fn apply_value(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        let name = args[index].as_str();
        let field = match name {
            "--layer" => &mut self.request.layer,
            "--profile" => &mut self.request.profile,
            "--detail" => &mut self.request.detail,
            _ => return self.apply_limit(args, index),
        };
        *field = required_arg(args, index, name)?.to_string();
        Ok(true)
    }
}
