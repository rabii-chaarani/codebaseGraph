use crate::storage::maintenance_generation_gate::names::component::component;

pub(super) fn valid(name: &[u8]) -> Option<&[u8]> {
    name.strip_prefix(b"gen-").filter(|id| component(id))
}
