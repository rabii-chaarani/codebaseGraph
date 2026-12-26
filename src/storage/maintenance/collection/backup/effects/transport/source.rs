use crate::storage::maintenance::collection::backup::{File, RootedDirectory};

mod require;

pub(super) struct Held<'a> {
    pub(super) database: &'a File,
    pub(super) manifest: &'a File,
    pub(super) source: &'a RootedDirectory,
    pub(super) payload: &'a File,
    pub(super) marker_wire: &'a [u8; 512],
}
