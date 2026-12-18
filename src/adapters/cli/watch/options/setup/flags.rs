use super::*;
impl SetupOptions {
    pub(super) fn flag(&mut self, flag: &str) -> bool {
        match flag {
            "-h" | "--help" => self.help = true,
            "--skip-mcp-config" => self.skip_mcp_config = true,
            "--dry-run" => self.dry_run = true,
            "--no-fts" => self.include_fts = false,
            "--json" => {}
            _ => return false,
        }
        true
    }
}
