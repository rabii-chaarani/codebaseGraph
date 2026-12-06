use super::GenerationMutation;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::generations::inventory::leaf::GenerationLeaf;

impl GenerationMutation<'_> {
    pub(crate) fn managed_root(&self) -> &RootedDirectory {
        self.managed
    }
    pub(crate) fn source_parent(&self) -> &RootedDirectory {
        self.parent
    }
    pub(crate) fn leaf(&self) -> &GenerationLeaf {
        self.leaf
    }
}
