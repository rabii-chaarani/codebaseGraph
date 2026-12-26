use super::super::super::profile::{is_edge_table, table_name};

pub(in crate::storage::maintenance::legacy::staging::connector) fn id_literal(
    bytes: &[u8],
    table: u8,
) -> bool {
    let Some(table) = table_name(table) else {
        return false;
    };
    let prefix = if is_edge_table(table) {
        b"edge".as_slice()
    } else {
        table.as_bytes()
    };
    bytes.len() == prefix.len() + 21
        && bytes.starts_with(prefix)
        && bytes[prefix.len()] == b':'
        && bytes[prefix.len() + 1..]
            .iter()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
}
