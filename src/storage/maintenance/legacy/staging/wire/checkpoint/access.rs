use super::super::seal::hash;
use super::{StagingProjectionCheckpoint, STAGING_CHECKPOINT_BYTES};

impl StagingProjectionCheckpoint {
    pub(crate) fn payload_name(&self) -> &[u8] {
        &self.row.name[..usize::from(self.row.name_len)]
    }
    pub(crate) fn finished(&self) -> bool {
        self.stage == 2
    }
    pub(crate) fn digest(&self) -> [u8; 32] {
        let mut b = [0; STAGING_CHECKPOINT_BYTES];
        self.encode(&mut b);
        hash(&b)
    }
    pub(crate) fn source_context(&self) -> [u8; 32] {
        self.source_context
    }
}
