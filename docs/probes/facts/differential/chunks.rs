pub struct Chunked<'a> {
    pub bytes: &'a [u8],
    pub chunk: usize,
    pub interrupts: usize,
}
mod read;
