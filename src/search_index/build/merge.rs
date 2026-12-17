use super::*;
use std::collections::BinaryHeap;
pub(super) fn merge_occurrence_runs(inputs: &[PathBuf], output: &Path) -> Result<(), NativeError> {
    let mut readers = inputs
        .iter()
        .map(|path| OccurrenceReader::open(path))
        .collect::<Result<Vec<_>, _>>()?;
    let mut heap = BinaryHeap::new();
    super::queue::initialize(&mut readers, &mut heap)?;
    let mut writer = BufWriter::new(File::create(output)?);
    write_magic(&mut writer, OCCURRENCES_MAGIC)?;
    while let Some(item) = heap.pop() {
        write_occurrence(&mut writer, &item.occurrence)?;

        super::queue::push(
            &mut heap,
            item.reader_index,
            &mut readers[item.reader_index],
        )?;
    }
    writer.flush()?;
    Ok(())
}
