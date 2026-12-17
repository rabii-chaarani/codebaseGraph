use super::*;
impl GraphQueryOptions {
    pub(super) fn consume_output(
        &mut self,
        args: &[String],
        index: usize,
        flag: &str,
        statement: &mut Option<String>,
    ) -> Result<usize, String> {
        match flag {
            "--json" => self.json = true,
            "--pretty" => {}
            "--output-format" | "--format" => {
                self.json = query_values::json(args, index)?;
                return Ok(2);
            }
            "--context" | "--output" => {
                required_arg(args, index, flag)?;
                return Ok(2);
            }
            other if other.starts_with('-') => return Err(query::unknown(other)),
            value => {
                if statement.is_some() {
                    return Err("graph-query accepts exactly one statement".to_string());
                }
                *statement = Some(value.to_string());
            }
        }
        Ok(1)
    }
}
