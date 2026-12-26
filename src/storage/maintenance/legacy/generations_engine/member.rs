use crate::storage::layout::generation::identifier::valid as valid_generation_id;

pub(super) fn candidate(entry: &[u8], current: &[u8]) -> bool {
    entry.starts_with(b"gen-") && valid_generation_id(entry) && entry[4..] != *current
}

pub(super) fn retain_smallest(name: &mut [u8; 128], len: &mut usize, entry: &[u8]) {
    if *len == 0 || entry < &name[..*len] {
        name.fill(0);
        name[..entry.len()].copy_from_slice(entry);
        *len = entry.len();
    }
}

pub(super) mod current;
pub(super) mod names;
pub(super) mod optional;
pub(super) mod runs;

mod source;
