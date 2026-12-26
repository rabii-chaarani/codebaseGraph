mod access;
mod chunk;

pub(super) struct PayloadName<'a> {
    pub(super) stem: &'a [u8],
    pub(super) csv: bool,
    pub(super) chunk: u64,
}
