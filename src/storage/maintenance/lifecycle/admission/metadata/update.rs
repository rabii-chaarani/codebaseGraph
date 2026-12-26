mod change;
mod image;
mod recovery;
mod view;

pub(crate) use change::prepare_metadata_control;
pub(crate) use recovery::prepare_metadata_recovery;

use super::super::ReservedBytes;
use crate::storage::maintenance::lifecycle::controls::CommitFact;

pub(crate) struct PreparedControlUpdate {
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) incarnation: [u8; 32],
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) before: Option<CommitFact>,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) next: CommitFact,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) images: ReservedBytes,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) effects: usize,
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) recovery: bool,
}
