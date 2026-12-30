use super::*;
impl NodeTables {
    pub(in super::super) fn read_catalog<S: ByteSource + ?Sized>(
        source: &S,
        memory: &CleanupMemory,
    ) -> Result<Self, NativeUnknown> {
        let mut tables = Self {
            nodes: [Node::default(); PROFILE_TABLES],
            seen: [false; PROFILE_TABLES],
            count: 0,
        };
        // The catalog validates the table count and its suffix after emitting
        // table events. Keep the node IDs local until the entire trace succeeds.
        trace_native_catalog43(source, memory, &mut |event| tables.record(event))?;
        Ok(tables)
    }
    fn record(&mut self, event: NativeCatalogEvent) -> Result<(), NativeUnknown> {
        match event {
            NativeCatalogEvent::Table { id, node: true, .. } => {
                self.nodes[self.count].id = id;
                self.count += 1;
            }
            NativeCatalogEvent::Index {
                table, name, kind, ..
            } => {
                let owner = self.nodes[..self.count]
                    .iter_mut()
                    .find(|node| node.id == table)
                    .ok_or(NativeUnknown::InvalidRange)?;
                owner.index = Some(Index { name, kind });
            }
            _ => {}
        }
        Ok(())
    }
}
