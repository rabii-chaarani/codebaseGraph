use super::{documents, modules, query, search, Connection, Database, ProbeResult, SystemConfig};
pub fn run(mode: &str, root: &std::path::Path, config: SystemConfig) -> ProbeResult {
    let dbpath = root.join("probe.ldb");

    if mode != "create" && mode != "reopen" {
        return Err("unknown mode".into());
    }
    let db = Database::new(&dbpath, config)?;
    let conn = Connection::new(&db)?;
    query(&conn, "LOAD json")?;
    query(&conn, "LOAD fts")?;
    modules::loaded_modules()?;

    if mode == "create" {
        documents::create(&conn, root)?;
        search::index(&conn)
    } else {
        search::reopen(&conn)
    }
}
