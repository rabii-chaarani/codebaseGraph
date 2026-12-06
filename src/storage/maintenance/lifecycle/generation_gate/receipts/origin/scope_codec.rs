use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::generation_gate::wire::field::field;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::decode::id_get;

pub(in crate::storage::maintenance::lifecycle::generation_gate) fn from_image(
    bytes: &[u8],
    start: usize,
) -> RootOriginBinding {
    RootOriginBinding {
        root: id_get(&bytes[start..start + 16]),
        coordination: id_get(&bytes[start + 16..start + 32]),
        cohort: id_get(&bytes[start + 32..start + 48]),
        publication_binding: id_get(&bytes[start + 48..start + 64]),
        incarnation: field(bytes, start + 64),
    }
}
