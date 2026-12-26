use crate::storage::maintenance::collection::backup::BackupAddress;

pub(super) fn valid_name(b: &[u8; 512]) -> bool {
    let n = usize::from(b[232]);
    n != 0
        && n <= 128
        && b[233 + n..361].iter().all(|byte| *byte == 0)
        && BackupAddress::parse(&b[233..233 + n]).is_some()
}
