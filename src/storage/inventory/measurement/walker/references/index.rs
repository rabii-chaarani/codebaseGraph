use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::super::table::{Lookup, Slots};

pub(in crate::storage::inventory::measurement::walker) struct KeyIndex {
    slots: Slots<64>,
    pub(super) limited: bool,
}

impl KeyIndex {
    pub(in crate::storage::inventory::measurement::walker) fn new(
        memory: &CleanupMemory,
    ) -> Result<Self, ResourceLimit> {
        Ok(Self {
            slots: Slots::new(memory)?,
            limited: false,
        })
    }

    pub(in crate::storage::inventory::measurement::walker) fn contains(
        &mut self,
        key: &[u8],
    ) -> bool {
        // A path observed on disk cannot extend the manifest's reference set.
        matches!(self.slots.find(key, false), Lookup::Present)
    }

    pub(super) fn insert(&mut self, key: &[u8]) -> bool {
        // A decoded length of 64 is insufficient: the raw input can contain
        // escaped or non-hex bytes that cannot name a registered artifact.
        if !key.iter().all(u8::is_ascii_hexdigit) {
            return false;
        }
        let recorded = !matches!(self.slots.find(key, true), Lookup::Full);
        self.limited |= !recorded;
        recorded
    }
}
