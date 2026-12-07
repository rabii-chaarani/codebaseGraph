use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::terminal::children::workspace_has_child_receipts;
use crate::storage::maintenance::collection::candidate::terminal::output::selection::Search;

impl Search<'_, '_> {
    pub(super) fn directory_empty(&self, directory: &RootedDirectory) -> std::io::Result<bool> {
        // Preserve the parent while known child receipts still need it for restart.
        if workspace_has_child_receipts(
            self.context.registry,
            directory.identity(),
            self.context.scope,
            self.context.memory,
            self.context.cancel,
        )
        .map_err(|_| std::io::ErrorKind::InvalidData)?
        {
            return Ok(false);
        }
        let mut contents = [0; 4096];
        let mut empty = true;
        directory.visit_entries(&mut contents, &mut |name| {
            if (self.context.cancel)() {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            if !matches!(name, b"." | b"..") {
                empty = false;
            }
            Ok(())
        })?;
        Ok(empty)
    }
}
