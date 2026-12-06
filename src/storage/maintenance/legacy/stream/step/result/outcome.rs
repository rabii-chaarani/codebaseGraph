#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage::maintenance::legacy::stream::step) enum Outcome {
    Data,
    Intent,
    Checkpoint,
    Done,
    Reset,
}
