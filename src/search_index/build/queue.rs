use super::*;
use std::collections::BinaryHeap;

pub(super) fn initialize(
    readers: &mut [OccurrenceReader],
    heap: &mut BinaryHeap<HeapOccurrence>,
) -> Result<(), NativeError> {
    for (index, reader) in readers.iter_mut().enumerate() {
        push(heap, index, reader)?;
    }
    Ok(())
}
pub(super) fn push(
    heap: &mut BinaryHeap<HeapOccurrence>,
    reader_index: usize,
    reader: &mut OccurrenceReader,
) -> Result<(), NativeError> {
    if let Some(occurrence) = reader.next()? {
        heap.push(HeapOccurrence {
            occurrence,
            reader_index,
        });
    }
    Ok(())
}
