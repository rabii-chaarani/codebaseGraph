use super::{bounded_image, Error, File, Problem};

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn read_matching_prefix(
    file: &File,
    read: &mut [u8],
    expected: &[u8],
    require_complete: bool,
) -> Result<usize, Error> {
    let found = bounded_image(file, read)?;
    if found > expected.len()
        || read[..found] != expected[..found]
        || (require_complete && found != expected.len())
    {
        return Err(Problem::Changed.into());
    }
    Ok(found)
}
