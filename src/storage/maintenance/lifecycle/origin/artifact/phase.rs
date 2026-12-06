mod order;

/// The four on-disk artifact milestones. Each discriminant is both the
/// encoded phase and the index of its frame in the receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum OriginPhase {
    Bound = 0,
    Writing = 1,
    Complete = 2,
    Published = 3,
}
