use super::super::super::StagingRowWitness;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::legacy::staging::association) enum StagingKey {
    Empty,
    Known(u8),
    Field { row: StagingRowWitness, field: u8 },
    FileSupportId(StagingRowWitness),
}
// Compact event recipes keep repeated full row witnesses out of visitor
// frames. Expansion happens once in the separate emission stage.
#[derive(Clone, Copy)]
pub(super) enum StagingField {
    Empty,
    Known(u8),
    Field(u8),
    FileSupportId,
}
