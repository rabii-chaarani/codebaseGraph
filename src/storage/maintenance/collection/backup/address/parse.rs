use super::BackupAddress;

mod digits;
mod key;

impl BackupAddress {
    pub(crate) fn parse(name: &[u8]) -> Option<Self> {
        if !name.starts_with(b".replaced-") || name.get(74) != Some(&b'-') {
            return None;
        }
        digits::parse(name.get(75..)?)?;
        let key = key::decode(name.get(10..74)?.try_into().ok()?)?;
        let mut owned = [0; 255];
        owned.get_mut(..name.len())?.copy_from_slice(name);
        Some(Self {
            key,
            name: owned,
            len: name.len() as u8,
        })
    }
}
