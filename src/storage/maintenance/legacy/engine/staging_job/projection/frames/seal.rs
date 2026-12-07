use super::super::super::super::staging::StagingAssociation;
use super::{stream, FixedControlError, Projection};

impl Projection<'_> {
    pub(in crate::storage::maintenance::legacy::engine::staging_job::projection) fn seal_frame(
        &self,
        association: &StagingAssociation,
    ) -> Result<stream::LegacyStreamAction, FixedControlError> {
        let mut bytes = [0; 512];
        association.encode(&mut bytes);
        self.frame(stream::LegacyFrameKind::StagingSeal, &bytes)
    }
}
