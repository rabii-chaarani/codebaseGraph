use super::super::super::{io, CandidateError};
use super::{ArtifactSlot, Control, MemoryBox, PreparedPrivateMetadata, Probe, RootedDirectory};
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

impl ArtifactSlot {
    pub(in crate::storage::maintenance::collection::candidate::artifact) fn open(
        probe: &Probe<'_>,
        scope: RootOriginBinding,
        metadata: MemoryBox<PreparedPrivateMetadata>,
    ) -> Result<Self, CandidateError> {
        let control = Control::decode(
            metadata.payload().ok_or(CandidateError::InvalidEvidence)?,
            scope,
        )?;
        let root = RootedDirectory::open_readonly_root(probe.domain.artifact_root(), scope.root)
            .map_err(io)?;
        #[cfg(all(test, debug_assertions))]
        super::super::super::fault::preparation_pause(scope.root, probe.cancel)?;
        Ok(Self {
            metadata,
            root,
            control,
        })
    }
}
