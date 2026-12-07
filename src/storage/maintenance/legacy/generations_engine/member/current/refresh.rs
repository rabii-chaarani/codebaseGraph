use super::{invalid, FixedControlError, LegacyNativeScope, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::member::current::read_active;
use crate::storage::maintenance::legacy::generations_engine::Job;

impl Job {
    pub(in crate::storage::maintenance::legacy::generations_engine) fn refresh_current(
        &mut self,
    ) -> Result<(), FixedControlError> {
        if self.mode == LegacyNativeScope::DefaultDirect {
            return Ok(());
        }
        let root = RootedDirectory::open_readonly_root(
            &self.storage,
            self.owner
                .as_ref()
                .unwrap()
                .closed_version()
                .root_identity(),
        )?;
        let current = read_active(&root)?;
        if self.member_name[4..usize::from(self.member_len)] == current.0[..usize::from(current.1)]
        {
            return Err(invalid());
        }
        self.current = Some(current.2);
        Ok(())
    }
}
