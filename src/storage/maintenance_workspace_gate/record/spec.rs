use crate::storage::locks::FileIdentity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::storage::maintenance_workspace_gate) struct RemovalSpec {
    pub(in crate::storage::maintenance_workspace_gate) kind: u8,
    pub(in crate::storage::maintenance_workspace_gate) root: FileIdentity,
    pub(in crate::storage::maintenance_workspace_gate) parent: FileIdentity,
    pub(in crate::storage::maintenance_workspace_gate) nonce: [u8; 32],
    pub(in crate::storage::maintenance_workspace_gate) parent_path: [u8; 32],
    pub(in crate::storage::maintenance_workspace_gate) name: [u8; 255],
    pub(in crate::storage::maintenance_workspace_gate) name_len: u8,
    pub(in crate::storage::maintenance_workspace_gate) source_epoch: u64,
    pub(in crate::storage::maintenance_workspace_gate) admission_epoch: u64,
    pub(in crate::storage::maintenance_workspace_gate) scope_digest: [u8; 32],
    pub(in crate::storage::maintenance_workspace_gate) present: u16,
    pub(in crate::storage::maintenance_workspace_gate) entries: [FileIdentity; 16],
    pub(in crate::storage::maintenance_workspace_gate) directory_nonces: [[u8; 32]; 3],
    pub(in crate::storage::maintenance_workspace_gate) entry_digests: [[u8; 32]; 16],
}
