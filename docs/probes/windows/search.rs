use super::{query, Connection, ProbeResult};
pub fn index(conn: &Connection<'_>) -> ProbeResult {
    query(conn, "CALL CREATE_FTS_INDEX('Documents', 'documents_index', ['title', 'text'], stemmer := 'english')")?;
    verify(conn, "FTS query did not return six")?;
    query(conn, "CHECKPOINT")?;
    println!("PASS_JSON_COPY_FTS_CREATE_QUERY");
    Ok(())
}
pub fn reopen(conn: &Connection<'_>) -> ProbeResult {
    verify(conn, "reopened FTS query did not return six")?;
    println!("PASS_FRESH_PROCESS_REOPEN_FTS_QUERY");
    Ok(())
}
fn verify(conn: &Connection<'_>, missing: &str) -> ProbeResult {
    let result = query(
        conn,
        "CALL QUERY_FTS_INDEX('Documents', 'documents_index', 'world') RETURN node.title",
    )?;
    if !result.contains("six") {
        return Err(missing.into());
    }
    query(conn, "CALL SHOW_LOADED_EXTENSIONS() RETURN *")?;
    Ok(())
}
