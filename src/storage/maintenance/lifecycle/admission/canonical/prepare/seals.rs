use super::locks;
use crate::storage::maintenance::lifecycle::admission::{Entry, RootOriginBinding};
use std::fs::File;

mod prepare;

pub(super) use prepare::capture;

pub(super) struct Seals {
    pub(super) locks: locks::Captured,
    pub(super) destination: Entry,
    pub(super) publisher_binding: Entry,
    pub(super) origin: RootOriginBinding,
    pub(super) _binding_file: File,
}
