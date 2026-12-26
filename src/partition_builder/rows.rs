use super::*;
type RowIndex = (Vec<String>, BTreeMap<String, String>);
pub(super) fn node_index(rows: &[GraphNodeRow]) -> RowIndex {
    row_index(rows.iter().map(|row| (row.id.as_str(), row.table.as_str())))
}
pub(super) fn edge_index(rows: &[GraphEdgeRow]) -> RowIndex {
    row_index(
        rows.iter()
            .map(|row| (row.id.as_str(), row.edge_type.as_str())),
    )
}
pub(super) fn row_index<'a>(rows: impl IntoIterator<Item = (&'a str, &'a str)>) -> RowIndex {
    let rows = rows.into_iter();
    let mut ids = Vec::with_capacity(rows.size_hint().0);
    let mut types = BTreeMap::new();
    for (id, kind) in rows {
        ids.push(id.to_owned());
        types.insert(id.to_owned(), kind.to_owned());
    }
    ids.sort();
    (ids, types)
}
