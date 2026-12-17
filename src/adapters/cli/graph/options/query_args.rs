use super::*;
impl GraphQueryOptions {
    pub(super) fn consume(
        &mut self,
        args: &[String],
        index: usize,
        statement: &mut Option<String>,
    ) -> Result<usize, String> {
        match args[index].as_str() {
            "-h" | "--help" => self.help = true,
            "--parameters" => {
                self.parameters = query_values::parameters(args, index)?;
                return Ok(2);
            }
            "--limit" => {
                self.limit = query_values::limit(args, index)?;
                return Ok(2);
            }
            other => return self.consume_output(args, index, other, statement),
        }
        Ok(1)
    }
}
