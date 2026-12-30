use super::*;
impl TransientPartition {
    pub(crate) fn plan_bytes<'a>(staging: &str, paths: impl Iterator<Item = &'a str>) -> u64 {
        // Owner slots, conservative path/key capacities and the extra retained
        // conflict diagnostic are reserved before parse-worker fanout.
        let fixed = (std::mem::size_of::<Option<Self>>() as u64)
            .saturating_add((staging.len() as u64).saturating_add(80).saturating_mul(2))
            .saturating_add(512);
        paths.fold(
            std::mem::size_of::<Vec<Option<Self>>>() as u64,
            |bytes, path| {
                bytes
                    .saturating_add(fixed)
                    .saturating_add((path.len() as u64).saturating_mul(2))
            },
        )
    }
    pub(crate) fn load(
        &self,
        expected: &ArtifactExpectations<'_>,
    ) -> Result<GraphPartition, NativeError> {
        let file = self.open_created()?;
        let partition =
            load_partition_file(file, &self.key, expected, super::super::Format::Current)?
                .ok_or_else(|| NativeError::InvalidInput("transient_artifact_invalid".into()))?;
        drop(self.open_created()?);
        Ok(partition)
    }
}
