mod capture;
mod checkpoint;
mod digest;
mod recheck;

use super::{FixedControlError, FixedControlKind, FixedControlProblem};
use crate::storage::locks::FileIdentity;
use std::fs::File;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FixedFileStamp {
    identity: FileIdentity,
    kind: FixedControlKind,
    len: u64,
    links: u64,
    pub(in crate::storage::locks) modified: [i64; 2],
    pub(in crate::storage::locks) changed: [i64; 2],
}
