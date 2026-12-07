//! Fixed hash tables for file identities and artifact-key membership.
//! Each slot carries a separate occupied byte, so any encoded identity
//! can be stored. Probing wraps within preallocated storage and stopping
//! at the first vacant slot is valid because a slot is never deleted.
//!
//! Full table and existing-key outcomes are distinct. A full table ends
//! precise accounting for new objects, while an already seen identity
//! confirms that its size was counted elsewhere in the observation.

use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ReservedBytes,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

pub(super) mod identity;
mod index;

const SLOTS: usize = 4096;

pub(super) struct Slots<const SIZE: usize>(ReservedBytes);

pub(super) enum Lookup {
    Present,
    Vacant,
    Full,
}

impl<const SIZE: usize> Slots<SIZE> {
    pub(super) fn new(memory: &CleanupMemory) -> Result<Self, ResourceLimit> {
        // Count the flag byte in the reservation as well as the key bytes.
        // This bounds storage even for a namespace with no repeated entries.
        let size = SLOTS * (SIZE + 1);
        let mut bytes = memory.reserve(size)?.bytes(size)?;
        bytes.as_mut_slice().fill(0);
        Ok(Self(bytes))
    }

    pub(super) fn find(&mut self, key: &[u8], insert: bool) -> Lookup {
        let width = SIZE + 1;
        let start = index::index(key) * width;
        let (before, after) = self.0.as_mut_slice().split_at_mut(start);
        // Probe from the hash position, wrapping once so every slot remains
        // reachable even when the occupied run spans the end of the buffer.
        for bytes in after
            .chunks_exact_mut(width)
            .chain(before.chunks_exact_mut(width))
        {
            // No slot is removed, so a vacancy proves the key is absent.
            if bytes[0] == 0 {
                // Membership checks leave the vacant slot available for the
                // next insertion, including when the table is near capacity.
                if insert {
                    bytes[0] = 1;
                    bytes[1..].copy_from_slice(key);
                }
                return Lookup::Vacant;
            }
            if bytes[1..] == *key {
                return Lookup::Present;
            }
        }
        Lookup::Full
    }
}
