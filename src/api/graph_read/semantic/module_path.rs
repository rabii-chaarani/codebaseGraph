use super::*;
impl File<'_> {
    pub(super) fn relative_import(&self, i: usize) -> Option<imports::Import<'_>> {
        if self.language == "rust" {
            self.rust_import(i)
        } else {
            self.ts_import(i)
        }
    }
    pub(super) fn direct_export(&self, n: usize) -> bool {
        if self.language == "rust" {
            self.public_rust(n)
        } else {
            self.named_export(n)
        }
    }
    pub(super) fn module_paths(&self, module: &str) -> (String, String) {
        let dir = self
            .path
            .rsplit_once('/')
            .map_or("", |(d, _)| &self.path[..=d.len()]);
        let stem = format!("{dir}{module}");
        if self.language == "rust" {
            (format!("{stem}.rs"), format!("{stem}/mod.rs"))
        } else {
            let ext = match self.language {
                "javascript" => "js",
                "tsx" => "tsx",
                _ => "ts",
            };
            (format!("{stem}.{ext}"), format!("{stem}/index.{ext}"))
        }
    }
}
