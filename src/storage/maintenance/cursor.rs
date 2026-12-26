//! Advisory selection and cursor state. Callers resolve and validate addresses.
mod address;
mod codec;
mod rotation;
mod selection;

#[cfg(test)]
mod tests;

pub(crate) use codec::CURSOR_BYTES;

const ADDRESS_BYTES: usize = 128;
const CATEGORIES: usize = 8;

/// Categories occupy stable slots in the persisted cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum WorkCategory {
    Canonical,
    TemporaryOrBackup,
    Run,
    Phase,
    Generation,
    LegacyNative,
    LegacySnapshot,
    DefaultDirect,
}

/// Caller supplies a lossless fixed-width logical address, not a truncated or
/// hashed path. This module neither resolves it nor certifies its association.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct CursorAddress(pub(crate) [u8; ADDRESS_BYTES]);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CursorFailure {
    Corrupt,
    DifferentInstallation,
}

pub(crate) struct MaintenanceCursor {
    installation: [u8; 32],
    next_category: u8,
    after: [Option<CursorAddress>; CATEGORIES],
}
pub(crate) struct FairSelection {
    next_category: u8,
    after: [Option<CursorAddress>; CATEGORIES],
    later: [Option<CursorAddress>; CATEGORIES],
    wrap: [Option<CursorAddress>; CATEGORIES],
}
