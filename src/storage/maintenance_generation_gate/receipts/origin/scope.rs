use crate::storage::locks::FileIdentity;

pub(in crate::storage::maintenance_generation_gate) mod decode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GenerationOriginScope {
    pub(crate) root: FileIdentity,
    pub(crate) coordination: FileIdentity,
    pub(crate) cohort: FileIdentity,
    pub(crate) publication_binding: FileIdentity,
    pub(crate) incarnation: [u8; 32],
}
