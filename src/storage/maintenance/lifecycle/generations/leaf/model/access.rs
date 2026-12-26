use super::PreparedGeneration;
use {
    crate::storage::maintenance::lifecycle::generations::inventory::leaf::GenerationLeaf,
    crate::storage::maintenance::lifecycle::generations::inventory::GenerationInventory,
};

impl PreparedGeneration {
    pub(crate) fn inventory(&self) -> &GenerationInventory {
        &self.selection.inventory
    }
    pub(crate) fn leaf(&self) -> &GenerationLeaf {
        self.selection.inventory.leaves[self.selection.selected]
            .as_ref()
            .unwrap()
    }
    #[cfg(test)]
    pub(crate) fn source_epoch_counter(&self) -> u64 {
        self.selection.inventory.source_epoch
    }
    /// Local validation/opens are charged separately before E; caller supplies
    /// the complete bounded journal/rename/unlink transition effect count.
    pub(crate) fn effect_entries(&self) -> usize {
        24
    }
}
