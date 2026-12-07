use crate::storage::layout::generation::identifier::valid as valid_generation_id;

pub(super) fn valid(name: &[u8]) -> Option<&[u8]> {
    name.strip_prefix(b"gen-")
        .filter(|id| valid_generation_id(id))
}
