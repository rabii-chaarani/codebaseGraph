use lbug::{Connection, Database, SystemConfig};
use std::path::PathBuf;
mod copy;
mod database;
mod documents;
mod modules;
mod negative;
mod search;
type ProbeResult = Result<(), Box<dyn std::error::Error>>;
fn query(conn: &Connection<'_>, sql: &str) -> Result<String, Box<dyn std::error::Error>> {
    let result = conn.query(sql)?;
    let text = result.to_string();
    println!("SQL {sql}\n{text}");
    Ok(text)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let mode = &args[1];
    let root = PathBuf::from(&args[2]);
    let config = SystemConfig::default()
        .buffer_pool_size(256 * 1024 * 1024)
        .max_num_threads(2);
    std::fs::create_dir_all(&root)?;
    if mode == "download-negative" {
        return negative::negative(&root, config);
    }
    codebase_graph::db_writer::preseed_ladybug_extensions(true)?;
    println!("PRESEEDED_JSON_FTS_FROM_DEFAULT_LIBRARY");
    database::run(mode, &root, config)
}
