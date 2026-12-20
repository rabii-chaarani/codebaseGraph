mod values;
use super::*;
use crate::adapters::required_arg;
impl McpServeOptions {
    pub(super) fn parse_refresh(
        &mut self,
        args: &[String],
        index: usize,
    ) -> Result<Option<usize>, String> {
        let flag = args[index].as_str();
        let value = || required_arg(args, index, flag);
        match flag {
            "--refresh-policy" => {
                self.refresh_policy = Some(values::parse_refresh_policy(value()?)?)
            }
            "--refresh-backend" => {
                self.refresh_backend = Some(values::parse_refresh_backend(value()?)?)
            }
            "--spill-chunk-mib" => self.spill_chunk_mib = Some(limits::positive(value()?, flag)?),
            "--max-parallelism" => self.max_parallelism = Some(limits::positive(value()?, flag)?),
            _ => return Ok(None),
        }
        Ok(Some(index + 2))
    }
}
