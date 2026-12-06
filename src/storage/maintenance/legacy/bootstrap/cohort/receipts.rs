mod current;

use crate::storage::locks::{FileIdentity, FixedFileStamp};
use std::fs::File;

pub(super) struct ReceiptProof {
    pub(super) artifact: FileIdentity,
    pub(super) cohort_stamp: FixedFileStamp,
    pub(super) scope_stamp: FixedFileStamp,
    pub(super) _artifact_pin: File,
}
