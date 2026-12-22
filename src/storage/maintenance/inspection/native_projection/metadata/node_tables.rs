use super::super::{
    trace_native_catalog43, ByteSource, CatalogCursor, CleanupMemory, NativeCatalogEvent,
    NativeUnknown, PROFILE_TABLES,
};

use crate::storage::maintenance::inspection::validation::Span;

#[derive(Clone, Copy)]
pub(super) struct Index {
    pub(super) name: Span,
    pub(super) kind: Span,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Node {
    pub(super) id: u64,
    pub(super) index: Option<Index>,
}

pub(super) struct NodeTables {
    nodes: [Node; PROFILE_TABLES],
    seen: [bool; PROFILE_TABLES],
    pub(super) count: usize,
}

impl NodeTables {
    pub(super) fn mark<S: ByteSource + ?Sized>(
        &mut self,
        reader: &CatalogCursor<'_, S>,
        table: u64,
    ) -> Result<Node, NativeUnknown> {
        // A duplicate metadata table could otherwise pass the count check
        // while omitting an expected catalog node.
        // Search the emitted prefix so unused sentinel slots cannot stand
        // in for an observed table.
        let slot = self.nodes[..self.count]
            .iter()
            .position(|node| node.id == table)
            .ok_or_else(|| reader.fail(table))?;
        if std::mem::replace(&mut self.seen[slot], true) {
            return Err(reader.fail(99));
        }
        Ok(self.nodes[slot])
    }
}

mod catalog;
