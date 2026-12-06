use super::super::{
    trace_native_catalog43, ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent,
    NativeUnknown, PROFILE_TABLES,
};

pub(super) struct NodeTables {
    ids: [u64; PROFILE_TABLES],
    seen: [bool; PROFILE_TABLES],
    pub(super) count: usize,
}

impl NodeTables {
    pub(super) fn read_catalog<S: ByteSource + ?Sized>(
        source: &S,
        memory: &CleanupMemory,
    ) -> Result<Self, NativeUnknown> {
        let mut ids = [u64::MAX; PROFILE_TABLES];
        let mut count = 0;
        // The catalog validates the table count and its suffix after emitting
        // table events. Keep the node IDs local until the entire trace succeeds.
        trace_native_catalog43(source, memory, &mut |event| {
            if let NativeCatalogEvent::Table { id, node: true, .. } = event {
                ids[count] = id;
                count += 1;
            }
            Ok(())
        })?;
        Ok(Self {
            ids,
            seen: [false; PROFILE_TABLES],
            count,
        })
    }

    pub(super) fn mark<S: ByteSource + ?Sized>(
        &mut self,
        reader: &CatalogCursor<'_, S>,
        table: u64,
    ) -> Result<(), NativeUnknown> {
        // A duplicate metadata table could otherwise pass the count check
        // while omitting an expected catalog node.
        // Search the emitted prefix so unused sentinel slots cannot stand
        // in for an observed table.
        let slot = self.ids[..self.count]
            .iter()
            .position(|id| *id == table)
            .ok_or_else(|| reader.fail(table))?;
        if std::mem::replace(&mut self.seen[slot], true) {
            return Err(reader.fail(99));
        }
        Ok(())
    }
}
