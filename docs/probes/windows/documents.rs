use super::{copy, query, Connection, ProbeResult};
pub fn create(conn: &Connection<'_>, root: &std::path::Path) -> ProbeResult {
    let json_path = root.join("documents.json");
    std::fs::write(
        &json_path,
        "[{\"ID\":1,\"title\":\"six\",\"text\":\"Hello World\"}]",
    )?;
    query(
        conn,
        "CREATE NODE TABLE Documents (ID INT64, title STRING, text STRING, PRIMARY KEY(ID))",
    )?;
    let copy = copy::statement(&json_path);
    query(conn, &copy)?;
    let rows = query(conn, "MATCH (d:Documents) RETURN d.title, d.text")?;
    if !rows.contains("six") || !rows.contains("Hello World") {
        return Err("JSON COPY did not yield expected row".into());
    }
    Ok(())
}
