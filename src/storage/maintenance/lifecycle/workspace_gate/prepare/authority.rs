use std::fs::File;
use std::path::PathBuf;

use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::collection::budget::MemoryBox;

use super::super::transport::Transport;

mod gate;
mod observe;
mod transport;

pub(super) struct Authority {
    pub(super) transport: MemoryBox<Transport>,
    _gate_file: File,
    pub(super) gate_stamp: FixedFileStamp,
    pub(super) gate: PathBuf,
    _parent_controls: RootedDirectory,
    pub(super) parent_root: PathBuf,
}

pub(super) use observe::observe;
