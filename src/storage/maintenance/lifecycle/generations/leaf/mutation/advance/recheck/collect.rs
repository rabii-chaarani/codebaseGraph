use crate::storage::maintenance::lifecycle::generations::inventory::leaf::GenerationLeaf;
use crate::storage::maintenance::lifecycle::generations::leaf::selection::Selection;

use super::super::exclusion::LockedGeneration;
use super::BoundChecks;

impl<'a> BoundChecks<'a> {
    pub(in crate::storage::maintenance::lifecycle::generations::leaf::mutation::advance) fn new(
        selection: &Selection,
        site: &'a LockedGeneration,
        leaf: GenerationLeaf,
    ) -> Self {
        let inventory = &selection.inventory;
        Self {
            site,
            leaf,
            generation: inventory.generation_id,
            generation_len: inventory.generation_len,
            directory: inventory.directory,
            current: selection.current,
            receipts: selection.receipts,
            detached: selection.detached,
        }
    }
}
