mod directory_error;
mod path;
mod regular;

#[cfg_attr(unix, path = "identity/unix.rs")]
#[cfg_attr(windows, path = "identity/windows.rs")]
#[cfg_attr(not(any(unix, windows)), path = "identity/unsupported.rs")]
mod native;

pub(crate) use self::directory_error::{directory_not_empty_error, is_directory_not_empty};
pub(crate) use self::native::{file_identity, file_link_count};
pub(crate) use self::path::path_identity;

pub(super) use self::regular::regular_unaliased;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct FileIdentity {
    volume: u64,
    index: u64,
}
impl FileIdentity {
    /// Fixed persistence facts only; these words confer no ownership.
    pub(crate) fn fixed_words(self) -> (u64, u64) {
        (self.volume, self.index)
    }
    pub(crate) fn from_fixed_words(volume: u64, index: u64) -> Self {
        // Preserve both filesystem identity words when reopening a fixed record.
        Self { volume, index }
    }
}
