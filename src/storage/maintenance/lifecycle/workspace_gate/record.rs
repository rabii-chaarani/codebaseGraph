mod decode;
mod encode;
mod hashes;
mod identity;
pub(super) mod spec;

const RECORD_BYTES: usize = 2048;
const MAGIC: &[u8; 8] = b"CGWREM01";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Fixed inline protocol/lease state: boxing would add a separately accounted allocation.
#[allow(clippy::large_enum_variant)]
pub(super) enum RemovalState {
    Idle,
    Removing(spec::RemovalSpec),
}
pub(in crate::storage) fn legacy_bootstrap_idle_image() -> [u8; RECORD_BYTES] {
    RemovalState::Idle.encode()
}
