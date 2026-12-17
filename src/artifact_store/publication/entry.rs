use super::*;
pub(super) fn verify(
    directory: &RootedDirectory,
    name: &[u8],
    expected: Option<crate::storage::locks::FileIdentity>,
) -> std::io::Result<()> {
    let Some(expected) = expected else {
        return Err(std::io::ErrorKind::InvalidData.into());
    };
    let file = directory.open_readonly_file(name)?;
    if file_identity(&file).map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidData))?
        != expected
    {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok(())
}
