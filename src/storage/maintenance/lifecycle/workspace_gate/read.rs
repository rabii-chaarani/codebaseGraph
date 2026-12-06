use crate::storage::locks::read_fixed_range;

pub(super) fn image<const N: usize>(file: &std::fs::File) -> std::io::Result<[u8; N]> {
    if file.metadata()?.len() != N as u64 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut bytes = [0; N];
    read_fixed_range(file, 0, &mut bytes)?;
    Ok(bytes)
}
