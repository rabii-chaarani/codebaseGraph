use crate::storage::locks::FileIdentity;

use super::{Lookup, Slots};

pub(in crate::storage::inventory::measurement::walker) fn record(
    slots: &mut Slots<16>,
    identity: FileIdentity,
) -> Lookup {
    let (volume, inode) = identity.fixed_words();
    let mut key = [0u8; 16];
    key[..8].copy_from_slice(&volume.to_le_bytes());
    key[8..].copy_from_slice(&inode.to_le_bytes());
    slots.find(&key, true)
}
