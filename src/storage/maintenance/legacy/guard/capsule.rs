mod read;
mod wire;

use super::{binding::Binding, disk::STATE_BYTES, record::Record};

pub(in crate::storage) use read::read_creation_capsule;

pub(in crate::storage) const SOURCE_CAPSULE_BYTES: usize = 2112;
pub(in crate::storage) const SOURCE_CAPSULE_OFFSET: u64 = STATE_BYTES;
pub(in crate::storage) const SOURCE_CAPSULE_STATE_BYTES: u64 =
    STATE_BYTES + SOURCE_CAPSULE_BYTES as u64;
#[derive(Clone, Copy)]
pub(in crate::storage) struct SourceCreationCapsule {
    pub(in crate::storage) mode: u8,
    pub(in crate::storage) template: Binding,
    pub(in crate::storage) permission: Record,
}
