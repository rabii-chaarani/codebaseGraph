use std::io::Write;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity};

use crate::storage::maintenance::lifecycle::generation_gate::gate::bootstrap::files::FreshGateFiles;

impl FreshGateFiles<'_> {
    pub(in crate::storage::maintenance::lifecycle::generation_gate::gate::bootstrap) fn create(
        &mut self,
        name: &'static [u8],
        bytes: &[u8],
    ) -> Result<FileIdentity, NativeError> {
        let mut file = self.root.create_new(name)?;
        let id = file_identity(&file)?;
        let slot = self.files.iter_mut().find(|v| v.is_none()).ok_or_else(|| {
            NativeError::InvalidInput("generation_gate_bootstrap_capacity".into())
        })?;
        *slot = Some((name, id));
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(id)
    }
}
