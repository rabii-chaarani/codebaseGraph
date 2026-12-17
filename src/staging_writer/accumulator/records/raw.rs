use super::*;
impl SpillRecord for RawRecord {
    type Key = RawKey;

    fn sort_key(&self) -> Self::Key {
        match self {
            Self::Node {
                table,
                id,
                source_order,
                ..
            } => RawKey::Node(table.clone(), id.clone(), *source_order),
            Self::Edge {
                table,
                id,
                source_order,
                ..
            } => RawKey::Edge(table.clone(), id.clone(), *source_order),
            Self::NodeType {
                id, source_order, ..
            } => RawKey::NodeType(id.clone(), *source_order),
        }
    }

    fn key_bytes(key: &Self::Key) -> usize {
        bytes(key)
    }
}
pub(super) fn bytes(key: &RawKey) -> usize {
    match key {
        RawKey::Node(table, id, _) | RawKey::Edge(table, id, _) => {
            table.len().saturating_add(id.len())
        }
        RawKey::NodeType(id, _) => id.len(),
    }
}
