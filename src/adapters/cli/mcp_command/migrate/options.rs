use super::*;
pub(super) fn parse(args: &[String]) -> Result<Migration, String> {
    let mut migration = Migration::default();
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--dry-run" => migration.dry_run = true,
            "--json" => {}
            "--repo-root" => {
                migration.root = Some(args.next().ok_or("Missing repository root")?.into())
            }
            "--client-config" => {
                let client = args.next().ok_or("Missing client name")?;
                let path = args.next().ok_or("Missing client config path")?;
                migration.extra.push((client.clone(), path.into()));
            }
            _ => return Err(format!("Unknown migration option {flag}")),
        }
    }
    Ok(migration)
}
