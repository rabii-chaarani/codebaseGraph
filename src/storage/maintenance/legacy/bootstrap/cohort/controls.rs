mod current;

use crate::storage::locks::{FixedFileStamp, COORDINATION_HEADER_BYTES};
use crate::storage::maintenance::legacy::guard::Binding;
use std::fs::File;
use std::path::PathBuf;

pub(super) struct RootProof {
    pub(super) path: PathBuf,
    pub(super) binding: Binding,
    pub(super) gate_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) owner_header: [u8; COORDINATION_HEADER_BYTES],
    pub(super) state_stamp: FixedFileStamp,
    pub(super) _root_pin: File,
    pub(super) state_pin: File,
}
