use super::{chunk, PayloadName};

impl<'a> PayloadName<'a> {
    pub(in crate::storage::maintenance::legacy::staging::profile) fn parse(
        name: &'a [u8],
    ) -> Option<Self> {
        if name.is_empty() || name.len() > 255 || !name.iter().copied().all(valid_byte) {
            return None;
        }
        let (stem, csv) = extension(name)?;
        let (stem, chunk) = chunk::split(stem)?;
        Some(Self { stem, csv, chunk })
    }
}

fn extension(name: &[u8]) -> Option<(&[u8], bool)> {
    name.strip_suffix(b".json")
        .map(|stem| (stem, false))
        .or_else(|| name.strip_suffix(b".csv").map(|stem| (stem, true)))
}

fn valid_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.')
}
