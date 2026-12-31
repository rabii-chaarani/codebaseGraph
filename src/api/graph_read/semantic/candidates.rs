use super::*;
use std::collections::BTreeSet;

impl File<'_> {
    // Match full identifier tokens, including the local spelling of an import.
    // An incomplete import is a coverage gap, never a proven use.
    pub fn labels<'a>(
        &'a self,
        original: &'a str,
        r: &mut Request,
    ) -> Result<Option<BTreeSet<&'a str>>> {
        let mut names = BTreeSet::from([original]);
        for (i, node) in self.nodes.iter().enumerate() {
            if i % 128 == 0 {
                check_cancel()?;
                if !r.budget.charge(0) {
                    return Ok(None);
                }
            }
            let entry = match node.kind {
                "use_declaration" if self.language == "rust" => self.rust_import(i),
                "import_from_statement" => self.import(i),
                "import_statement" if self.language == "typescript" => self.ts_import(i),
                "import_statement" => return Ok(None),
                _ => continue,
            };
            let Some(import) = entry else { return Ok(None) };
            if import.original == original {
                names.insert(import.local);
            }
        }
        Ok(Some(names))
    }
}
