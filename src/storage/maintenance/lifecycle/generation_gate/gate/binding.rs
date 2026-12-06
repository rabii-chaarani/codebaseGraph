use crate::storage::locks::FileIdentity;

use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

mod decode;
mod encode;

#[derive(Clone, Copy)]
pub(in crate::storage) struct GateBinding {
    pub(in crate::storage) managed: FileIdentity,
    pub(in crate::storage) generations: FileIdentity,
    pub(in crate::storage) writer: FileIdentity,
    pub(in crate::storage) gate: FileIdentity,
    pub(in crate::storage) binding: FileIdentity,
    pub(in crate::storage) data: [FileIdentity; 2],
    pub(in crate::storage) selector: FileIdentity,
    pub(in crate::storage) parent: RootOriginBinding,
    pub(in crate::storage) nonce: [u8; 32],
}
