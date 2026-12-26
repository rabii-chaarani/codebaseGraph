use std::fs::File;

pub(crate) fn read_fixed_range(file: &File, offset: u64, bytes: &mut [u8]) -> std::io::Result<()> {
    super::platform::read_exact_at(file, offset, bytes)
}
