use super::super::super::super::super::{invalid, FixedControlError};
use super::super::staging::StagingAssociation;
use super::Sequence;
use sha2::Digest;

impl Sequence {
    pub(in crate::storage::maintenance::legacy::engine::staging_job::retire::membership) fn verify(
        self,
        association: &StagingAssociation,
    ) -> Result<(), FixedControlError> {
        if self.current.is_some()
            || self.payloads != association.payload_count()
            || self.rows != association.row_count()
            || <[u8; 32]>::from(self.digest.finalize()) != association.certificate_set_digest()
        {
            return Err(invalid());
        }
        Ok(())
    }
}
