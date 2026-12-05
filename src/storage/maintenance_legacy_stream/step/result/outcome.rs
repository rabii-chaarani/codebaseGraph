mod committed;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage::maintenance_legacy_stream::step) enum Outcome {
    Data,
    Intent,
    Checkpoint,
    Done,
    Reset,
}
