use super::*;
impl MaterializeOptions {
    pub(super) fn apply_limit(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        match args[index].as_str() {
            "--spill-chunk-mib" => {
                self.input.spill_chunk_mib = Some(parse_positive_u64(args, index)?)
            }
            "--max-parallelism" => {
                let value = parse_positive_u64(args, index)?;
                self.input.max_parallelism =
                    Some(usize::try_from(value).map_err(|_| {
                        format!("{} exceeds this platform's usize range", args[index])
                    })?);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
fn parse_positive_u64(args: &[String], option_index: usize) -> Result<u64, String> {
    let option = &args[option_index];
    let value = args
        .get(option_index + 1)
        .ok_or_else(|| format!("{option} requires a positive integer"))?
        .parse::<u64>()
        .map_err(|_| format!("{option} requires a positive integer"))?;
    if value == 0 {
        return Err(format!("{option} requires a positive integer"));
    }
    Ok(value)
}
