use super::*;
impl Drop for TransientPartition {
    fn drop(&mut self) {
        // Replacements/aliases remain at their own paths. Never recurse or move
        // the parent or a neighbor; only the exact file we exclusively created.
        if (self.nonce.is_none() && self.stamp.is_none()) || self.open_created().is_err() {
            return;
        }
        if let Ok(parent) =
            crate::storage::locks::RootedDirectory::open(self.path.parent().unwrap(), self.parent)
        {
            let _ = parent.unlink_file(
                self.path.file_name().unwrap().as_encoded_bytes(),
                self.identity,
            );
            let _ = parent.sync_namespace();
        }
    }
}
