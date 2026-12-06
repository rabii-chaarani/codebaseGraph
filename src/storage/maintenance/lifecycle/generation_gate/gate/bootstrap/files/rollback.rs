use crate::storage::maintenance::lifecycle::generation_gate::gate::bootstrap::files::FreshGateFiles;

impl Drop for FreshGateFiles<'_> {
    fn drop(&mut self) {
        if !self.active {
            for (name, id) in self.files.iter().rev().flatten() {
                let _ = self.root.unlink_file(name, *id);
            }
            let _ = self.root.sync_namespace();
        }
    }
}
