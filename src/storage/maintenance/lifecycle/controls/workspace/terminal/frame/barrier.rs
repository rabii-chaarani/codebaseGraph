use super::super::FixedControlError;
use crate::storage::locks::FileIdentity;
use std::fs::File;
use std::path::PathBuf;

mod absent;
mod check;
mod directory;
mod observe;
mod record;

/// A sealed registry may have disappeared. Its absence is tied to the pinned
/// parent, so a path cannot be silently replaced before applying terminal work.
/// The name buffer stays inline for the charged fixed-memory operation.
#[allow(clippy::large_enum_variant)]
pub(super) enum TerminalBarrierDirectory {
    Present {
        path: PathBuf,
        identity: FileIdentity,
        _pin: File,
    },
    Absent {
        parent: PathBuf,
        identity: FileIdentity,
        name: [u8; 255],
        name_len: u8,
        _pin: File,
    },
}
