use super::super::{ByteSource, CleanupMemory, NativeUnknown};
use super::{table, NativeMetadataEvent, NativeMetadataTraceFacts};

mod input;
mod memory;

/// Visit first-checkpoint metadata framing for chunks, versions, and indexes.
pub(in crate::storage::maintenance::inspection::native_projection) fn trace_native_metadata43<
    S: ByteSource + ?Sized,
>(
    source: &S,
    memory: &CleanupMemory,
    emit: &mut impl FnMut(NativeMetadataEvent) -> Result<(), NativeUnknown>,
) -> Result<NativeMetadataTraceFacts, NativeUnknown> {
    let _reservation = memory::reserve::<S>(memory)?;
    let mut frames = input::Frames::open(source, memory)?;
    let mut facts = NativeMetadataTraceFacts {
        tables: frames.tables,
        ..Default::default()
    };
    let available = frames.available;
    for _ in 0..frames.tables {
        let id = frames.next_table()?;
        table::trace(&mut frames.reader, id, available, memory, &mut facts, emit)?;
    }
    facts.consumed_bytes = frames.consumed_bytes();
    Ok(facts)
}
