use super::{Connection, Database, ProbeResult, SystemConfig};
pub fn negative(root: &std::path::Path, config: SystemConfig) -> ProbeResult {
    let db = Database::new(root.join("negative.ldb"), config)?;
    let conn = Connection::new(&db)?;
    match conn.query("INSTALL json") {
        Ok(_) => return Err("negative control unexpectedly installed json".into()),
        Err(error) => {
            let detail = error.to_string();
            println!("EXPECTED_DOWNLOAD_FAILURE {detail}");
            if !detail.contains("Failed to download extension: json")
                || !detail.contains("Proxy connection failed")
            {
                return Err("negative control failed for an unrelated reason".into());
            }
        }
    }
    Ok(())
}
