/// The phases recorded in a durable legacy source slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum LegacyPhase {
    Active = 0,
    Preparing = 1,
    Retiring = 2,
    Removed = 3,
}
