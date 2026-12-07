use super::super::super::super::super::{invalid, LegacyClosedVersion, RootedDirectory};
use super::super::{stream, CleanupMemory, FixedControlError, MemoryBox, StagingJob};
use super::Observed;

impl Observed {
    pub(in crate::storage::maintenance::legacy::engine::staging_job::prepare::job) fn bind(
        self,
        root: RootedDirectory,
        header: Option<&stream::LegacyStreamHeader>,
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<StagingJob>, FixedControlError> {
        let original = original_source(&self, header)?;
        let floor = memory
            .reserve(std::mem::size_of::<StagingJob>() + 32768)
            .map_err(FixedControlError::Resource)?;
        MemoryBox::new(
            StagingJob {
                scope: self.scope,
                owner: self.owner,
                root,
                original,
                projection: None,
                pending: None,
                seal: None,
                _floor: floor,
            },
            memory,
        )
        .map_err(FixedControlError::Resource)
    }
}

fn original_source(
    observed: &Observed,
    header: Option<&stream::LegacyStreamHeader>,
) -> Result<Option<LegacyClosedVersion>, FixedControlError> {
    let original = header
        .and_then(|value| value.source_version())
        .or(observed.actual);
    if let (Some(original), Some(owner)) = (original, observed.owner.as_ref()) {
        if !owner.closed_version().same_job_source(&original) {
            return Err(invalid());
        }
    }
    Ok(original)
}
