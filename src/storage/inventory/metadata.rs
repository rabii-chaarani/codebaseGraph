use std::fs::Metadata;

#[cfg(unix)]
pub(super) fn identity(m: &Metadata) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    Some((m.dev(), m.ino()))
}
#[cfg(not(unix))]
pub(super) fn identity(_: &Metadata) -> Option<(u64, u64)> {
    None
}
#[cfg(unix)]
pub(in crate::storage) fn allocation(m: &Metadata) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    m.blocks().checked_mul(512)
}
#[cfg(not(unix))]
pub(in crate::storage) fn allocation(_: &Metadata) -> Option<u64> {
    None
}
