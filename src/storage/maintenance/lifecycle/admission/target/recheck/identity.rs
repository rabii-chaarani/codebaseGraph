mod directory;

use super::super::super::{check_entry_identity, Kind};
use super::{AdmissionError, PreparedTargetBinding};

impl PreparedTargetBinding {
    pub(super) fn recheck_identity(
        &mut self,
        charge: &mut impl FnMut() -> Result<(), AdmissionError>,
    ) -> Result<(), AdmissionError> {
        charge()?;
        directory::check_root(&self.root, &mut self.scratch)?;
        charge()?;
        check_entry_identity(
            &self.coordination.path,
            self.coordination.kind,
            self.coordination.stamp,
            &mut self.scratch,
        )?;
        charge()?;
        check_entry_identity(
            &self.binding.config_path,
            Kind::File,
            self.binding.config_stamp,
            &mut self.scratch,
        )?;
        for (entry, pin) in [
            (&self.repository, &self._repository_file),
            (&self.state, &self._state_file),
        ] {
            charge()?;
            directory::check_parent(entry, pin, &mut self.scratch)?;
        }
        Ok(())
    }
}
