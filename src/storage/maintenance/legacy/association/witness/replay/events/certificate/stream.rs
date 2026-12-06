mod advance;
mod event;
mod identity;

#[derive(Default)]
pub(super) struct Stream {
    pub(super) chain: [u8; 32],
    pub(super) count: u64,
    ordinal: u64,
}
