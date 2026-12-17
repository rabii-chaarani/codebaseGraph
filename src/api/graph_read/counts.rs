use super::*;
pub(crate) fn count_graph_nodes(db_path: &Path) -> Result<u64, String> {
    let db = retry_transient_database(READ_RETRY_POLICY, || open_ladybug_database(db_path, true))
        .map_err(|error| error.to_string())?;
    let conn = connect_ladybug_database(&db).map_err(|error| error.to_string())?;
    count(
        &conn,
        "MATCH (n) RETURN count(n) AS total_nodes LIMIT 1",
        "graph health",
        "node count",
    )
}
pub(crate) fn count_graph_edges(db_path: &Path) -> Result<u64, String> {
    let db = retry_transient_database(READ_RETRY_POLICY, || open_ladybug_database(db_path, true))
        .map_err(|error| error.to_string())?;
    let conn = connect_ladybug_database(&db).map_err(|error| error.to_string())?;
    count(
        &conn,
        "MATCH ()-[r]->() RETURN count(r) AS total_edges LIMIT 1",
        "graph edge count",
        "count",
    )
}
fn count(conn: &Connection, statement: &str, name: &str, label: &str) -> Result<u64, String> {
    let mut result = conn
        .query(statement)
        .map_err(|error| format!("failed to query {name}: {error}"))?;
    let row = result
        .next()
        .ok_or_else(|| format!("{name} query returned no rows"))?;
    row.first()
        .and_then(value_to_u64)
        .ok_or_else(|| format!("{name} query returned a non-numeric {label}"))
}
