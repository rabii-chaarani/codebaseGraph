use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::generations::inventory::leaf::GenerationLeaf;

mod advance;

pub(crate) struct GenerationMutation<'a> {
    pub(super) managed: &'a RootedDirectory,
    pub(super) parent: &'a RootedDirectory,
    pub(super) leaf: &'a GenerationLeaf,
}

mod access;
