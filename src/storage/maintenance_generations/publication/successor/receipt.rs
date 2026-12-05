use crate::storage::locks::FileIdentity;

pub(in crate::storage::maintenance_generations::publication) struct SuccessorReceipt {
    pub(in crate::storage::maintenance_generations::publication) generation: [u8; 128],
    pub(in crate::storage::maintenance_generations::publication) generation_len: u8,
    pub(in crate::storage::maintenance_generations::publication) directory: FileIdentity,
    pub(in crate::storage::maintenance_generations::publication) origin: FileIdentity,
    pub(in crate::storage::maintenance_generations::publication) digest: [u8; 32],
}
