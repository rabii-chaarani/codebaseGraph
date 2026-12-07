mod check;
mod construct;
mod lock;
mod open;

use super::{FixedFileStamp, Kind, PathBuf};

pub(in crate::storage::maintenance::lifecycle::admission) use check::{
    check_entry, check_entry_identity,
};

#[derive(Clone)]
pub(in crate::storage::maintenance::lifecycle::admission) struct Entry {
    pub(in crate::storage::maintenance::lifecycle::admission) path: PathBuf,
    pub(in crate::storage::maintenance::lifecycle::admission) kind: Kind,
    pub(in crate::storage::maintenance::lifecycle::admission) stamp: Option<FixedFileStamp>,
}
