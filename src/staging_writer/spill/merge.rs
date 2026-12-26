use super::*;
pub(super) fn merge_run_group<T: SpillRecord>(
    inputs: &[RunDescriptor],
    output: &Path,
    metrics: &SpillMetrics,
) -> Result<RunDescriptor, NativeError> {
    let mut stream = SortedStream::<T>::open(inputs, metrics.clone(), false)?;
    let mut writer = BufWriter::new(StagingOutputFile::create(output)?);
    while let Some(item) = stream.next_encoded()? {
        write_encoded(&mut writer, &item.encoded, metrics)?;
    }
    finish_output(writer)?;
    drop(stream);
    for input in inputs {
        fs::remove_file(&input.path)?;
    }
    Ok(RunDescriptor {
        path: output.to_path_buf(),
    })
}

pub(super) fn heap_item_bytes<T: SpillRecord>(
    key: &T::Key,
    encoded: &[u8],
) -> Result<usize, NativeError> {
    encoded
        .len()
        .checked_mul(2)
        .and_then(|bytes| bytes.checked_add(T::key_bytes(key)))
        .and_then(|bytes| bytes.checked_add(std::mem::size_of::<HeapItem<T>>()))
        .ok_or_else(|| NativeError::InvalidInput("merge record size overflow".into()))
}
