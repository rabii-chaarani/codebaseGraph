use super::{links, WorkspaceBinding};
use {
    crate::storage::maintenance::lifecycle::controls::identity_from,
    crate::storage::maintenance::lifecycle::controls::ControlFailure,
};

mod shape;

impl WorkspaceBinding {
    pub(in super::super::super) fn decode(bytes: &[u8]) -> Result<Self, ControlFailure> {
        shape::validate(bytes)?;
        Ok(Self {
            kind: bytes[8],
            root: identity_from(&bytes[16..32]),
            owner: identity_from(&bytes[32..48]),
            registry: identity_from(&bytes[48..64]),
            parent_root: identity_from(&bytes[64..80]),
            parent_coordination: identity_from(&bytes[80..96]),
            parent_cohort: identity_from(&bytes[96..112]),
            publication_binding: identity_from(&bytes[112..128]),
            nonce: bytes[128..160].try_into().unwrap(),
            parent_nonce: bytes[160..192].try_into().unwrap(),
            writers: identity_from(&bytes[192..208]),
            origins: identity_from(&bytes[208..224]),
            parent_record: (bytes[9] == 1).then(|| identity_from(&bytes[224..240])),
            startup_gate: identity_from(&bytes[240..256]),
            origins_nonce: bytes[352..384].try_into().unwrap(),
            created_directories: links::directories(bytes),
        })
    }
}
