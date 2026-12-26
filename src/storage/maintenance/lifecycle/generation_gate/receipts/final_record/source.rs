use crate::storage::locks::FileIdentity;

#[derive(Clone, Copy)]
pub(crate) struct FinalSource {
    pub(crate) generation: [u8; 128],
    pub(crate) generation_len: u8,
    pub(crate) directory: FileIdentity,
    pub(crate) managed: FileIdentity,
    pub(crate) receipt: FileIdentity,
}
