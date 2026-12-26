mod classify;
mod connector;
mod filename;
mod kind;
mod names;

pub(crate) use classify::staging_profile;
pub(in crate::storage::maintenance::legacy::staging) use names::{is_edge_table, table_name};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StagingPayloadKind {
    Node,
    Edge,
    Connector,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StagingProfile {
    pub(crate) kind: StagingPayloadKind,
    pub(crate) table: u8,
    pub(crate) from: u8,
    pub(crate) to: u8,
    pub(crate) chunk: u64,
}
