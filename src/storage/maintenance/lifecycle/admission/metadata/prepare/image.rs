mod capture;
mod read;
mod verify;

use super::super::super::ReservedBytes;
use crate::storage::maintenance::lifecycle::controls::{CommitFact, RecoveryStep};
use std::fs::File;

pub(super) struct Images {
    pub(super) bytes: ReservedBytes,
    pub(super) committed: Option<CommitFact>,
    pub(super) recovery: RecoveryStep,
    pub(super) _selector_file: File,
}

pub(super) use capture::capture;
