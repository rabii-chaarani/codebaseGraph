use std::io;
use std::path::Path;

use crate::storage::locks::RootedDirectory;

use super::{Role, Walker};

mod selector;

impl Walker<'_> {
    pub(super) fn observe_active(
        &mut self,
        root: &RootedDirectory,
        storage: &Path,
    ) -> io::Result<()> {
        let active = selector::read(root)?;
        self.selection.active.set(&active.generation_id);
        let generations = root.open_directory_readonly(b"generations")?;
        let generation = generations.open_directory_readonly(self.selection.active.get())?;
        self.scan_references(generation.open_readonly_file(b"manifest.json")?)?;
        let name = std::str::from_utf8(self.selection.active.get())
            .map_err(|_| io::ErrorKind::InvalidData)?;
        self.walk(
            generation,
            Role::ActiveGraph,
            &storage.join("generations").join(name),
        )
    }
}
