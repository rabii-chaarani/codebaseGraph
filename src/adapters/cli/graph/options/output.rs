use super::*;
impl MetadataOutputOptions {
    pub(super) fn consume(
        &mut self,
        args: &[String],
        index: usize,
    ) -> Result<Option<usize>, String> {
        match args[index].as_str() {
            "-h" | "--help" => self.help = true,
            "--json" => self.format = "json".to_string(),
            "--pretty" => self.pretty = true,
            "--format" | "--output-format" => {
                self.format = format_value(args, index)?;
                return Ok(Some(2));
            }
            _ => return Ok(None),
        }
        Ok(Some(1))
    }
}
fn format_value(args: &[String], index: usize) -> Result<String, String> {
    let value = args
        .get(index + 1)
        .ok_or_else(|| "--format requires json or block".to_string())?;
    if value != "json" && value != "block" {
        return Err("--format must be json or block".to_string());
    }
    Ok(value.clone())
}
