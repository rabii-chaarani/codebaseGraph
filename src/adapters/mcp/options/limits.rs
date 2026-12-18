use super::*;
use crate::adapters::required_arg;
fn parse_positive_u64(value: &str, option: &str) -> Result<u64, String> {
    value
        .parse::<u64>()
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(|| format!("{option} must be a positive integer"))
}

fn parse_positive_usize(value: &str, option: &str) -> Result<usize, String> {
    value
        .parse::<usize>()
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(|| format!("{option} must be a positive integer"))
}
impl McpServeOptions {
    pub(super) fn parse_limits(
        &mut self,
        args: &[String],
        index: usize,
    ) -> Result<Option<usize>, String> {
        let flag = args[index].as_str();
        let value = || required_arg(args, index, flag);
        match flag {
            "--spill-chunk-mib" => self.spill_chunk_mib = Some(parse_positive_u64(value()?, flag)?),
            "--max-parallelism" => {
                self.max_parallelism = Some(parse_positive_usize(value()?, flag)?)
            }
            _ => return Ok(None),
        }
        Ok(Some(index + 2))
    }
}
