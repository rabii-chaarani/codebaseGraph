use super::*;
pub(super) fn read_snapshotted_source(snapshot: &SourceSnapshot) -> Result<String, NativeError> {
    let source_capacity = usize::try_from(snapshot.byte_len).map_err(|_| {
        NativeError::InvalidInput(format!(
            "source is too large to represent on this platform: {}",
            snapshot.path
        ))
    })?;
    let mut source = String::new();
    source.try_reserve_exact(source_capacity).map_err(|error| {
        NativeError::Io(std::io::Error::other(format!(
            "failed to reserve source buffer: {error}"
        )))
    })?;
    File::open(&snapshot.absolute_path)?.read_to_string(&mut source)?;
    if source.len() as u64 != snapshot.byte_len
        || hash::sha256_file(std::path::Path::new(&snapshot.absolute_path))?
            != snapshot.content_hash
    {
        return Err(NativeError::InvalidInput(format!(
            "source snapshot changed before parsing: {}",
            snapshot.path
        )));
    }
    Ok(source)
}
