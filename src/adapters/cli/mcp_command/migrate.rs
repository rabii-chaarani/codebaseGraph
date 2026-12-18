use super::*;
use crate::api::lifecycle::Migration;
pub(super) fn run(args: &[String], stdout: &mut impl Write) -> Result<(), String> {
    let mut migration = Migration::default();
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        match flag.as_str(){
            "--dry-run"=>migration.dry_run=true,
            "--json"=>{},
            "--repo-root"=>migration.root=Some(args.next().ok_or("Missing repository root")?.into()),
            "--client-config"=> {
                let client=args.next().ok_or("Missing client name")?;
                let path=args.next().ok_or("Missing client config path")?;
                migration.extra.push((client.clone(),path.into()));
            }
            "--help"|"-h"=>return writeln!(stdout,"codebase-graph mcp migrate [--repo-root PATH] [--client-config CLIENT PATH] [--dry-run] [--json]").map_err(|e|e.to_string()),
            _=>return Err(format!("Unknown migration option {flag}")),
        }
    }
    let report = migration.run(crate::adapters::cli::install::verify_migration)?;
    writeln!(stdout, "{report:#}").map_err(|e| e.to_string())
}
