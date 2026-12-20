use crate::storage::maintenance::legacy::tables::{COLUMN_TABLES, NODE_TABLES, TABLE_NAMES};

// Staging accepts producer tables, never the native FROM_ and TO_ endpoint tables.
pub(in crate::storage::maintenance::legacy::staging) fn table_name(
    index: u8,
) -> Option<&'static str> {
    TABLE_NAMES[..NODE_TABLES].get(usize::from(index)).copied()
}

pub(super) fn stem_equal(raw: &[u8], table: &str) -> bool {
    raw.len() == table.len()
        && raw
            .iter()
            .zip(table.bytes())
            .all(|(a, b)| *a == b.to_ascii_lowercase())
}

pub(super) fn table_index(stem: &[u8]) -> Option<u8> {
    TABLE_NAMES[..NODE_TABLES]
        .iter()
        .position(|name| stem_equal(stem, name))
        .map(|i| i as u8)
}

pub(in crate::storage::maintenance::legacy::staging) fn is_edge_table(table: &str) -> bool {
    edge_names().contains(&table)
}

pub(super) fn edge_names() -> &'static [&'static str] {
    &TABLE_NAMES[COLUMN_TABLES..NODE_TABLES]
}

#[cfg(test)]
#[test]
fn producer_names_stop_before_native_endpoint_tables() {
    for (index, name) in [
        (0, "APIEndpoint"),
        (36, "Variable"),
        (37, "Assigns"),
        (61, "UsesSecret"),
    ] {
        assert_eq!(table_name(index), Some(name));
        assert_eq!(
            table_index(name.to_ascii_lowercase().as_bytes()),
            Some(index)
        );
        assert_eq!(is_edge_table(name), index >= 37);
    }
    assert_eq!(table_name(62), None);
    assert_eq!(table_name(u8::MAX), None);
    assert_eq!(table_index(b"from_assigns"), None);
    assert!(!is_edge_table("FROM_Assigns"));
}
