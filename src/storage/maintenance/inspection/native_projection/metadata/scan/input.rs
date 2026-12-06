use super::super::super::CatalogCursor;
use super::super::node_tables::NodeTables;
use super::{ByteSource, NativeUnknown};

mod open;

pub(super) struct Frames<'a, S: ByteSource + ?Sized> {
    nodes: NodeTables,
    start: u64,
    pub(super) reader: CatalogCursor<'a, S>,
    pub(super) tables: u64,
    pub(super) available: u64,
}

impl<S: ByteSource + ?Sized> Frames<'_, S> {
    pub(super) fn next_table(&mut self) -> Result<u64, NativeUnknown> {
        // Check the catalog-backed identity before the caller can emit any
        // records for this metadata table.
        let id = self.reader.u64()?;
        self.nodes.mark(&self.reader, id)?;
        Ok(id)
    }

    pub(super) fn consumed_bytes(&self) -> u64 {
        self.reader.at - self.start
    }
}
