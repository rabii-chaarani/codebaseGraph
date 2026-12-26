pub(super) fn positive<T>(value: &str, option: &str) -> Result<T, String>
where
    T: std::str::FromStr + From<u8> + PartialOrd,
{
    value
        .parse::<T>()
        .ok()
        .filter(|value| *value > T::from(0))
        .ok_or_else(|| format!("{option} must be a positive integer"))
}

impl super::McpServeOptions {
    pub(super) fn apply_limit(
        &mut self,
        flag: &str,
        args: &[String],
        index: usize,
    ) -> Result<Option<usize>, String> {
        let value = || crate::adapters::required_arg(args, index, flag);
        match flag {
            "--spill-chunk-mib" => self.spill_chunk_mib = Some(positive(value()?, flag)?),
            "--max-parallelism" => self.max_parallelism = Some(positive(value()?, flag)?),
            _ => return Ok(None),
        }
        Ok(Some(index + 2))
    }
}
