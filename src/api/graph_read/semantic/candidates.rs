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
            match node.kind {
                "import_from_statement" => {
                    let Some(import) = self.import(i) else {
                        return Ok(None);
                    };
                    if import.original == original {
                        names.insert(import.local);
                    }
                }
                "import_statement" => return Ok(None),
                _ => (),
            }
        }
        Ok(Some(names))
    }
}
