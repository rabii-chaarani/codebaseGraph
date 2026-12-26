mod capture;

use super::super::super::Entry;
use std::fs::File;

pub(super) struct TargetScope {
    pub(super) root: Entry,
    pub(super) root_file: File,
    pub(super) coordination: Entry,
    pub(super) coordination_file: Option<File>,
    pub(super) legacy: bool,
    pub(super) nonce: [u8; 32],
}
