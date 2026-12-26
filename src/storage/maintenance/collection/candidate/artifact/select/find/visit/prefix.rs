mod canonical;

use super::super::super::super::super::key::lower_hex;
use super::super::super::super::address::temp_address;
use super::{RootedDirectory, Visit, WorkCategory};
use std::io;

impl Visit<'_> {
    pub(super) fn prefix(
        &mut self,
        root: &RootedDirectory,
        name: &[u8],
        scratch: &mut [u8; 4096],
    ) -> io::Result<()> {
        if (self.cancel)() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        if let Some(address) = temp_address(name) {
            if self
                .category
                .is_none_or(|category| category == WorkCategory::TemporaryOrBackup)
            {
                self.select
                    .observe(WorkCategory::TemporaryOrBackup, address);
            }
            self.report.inspected_entries = self.report.inspected_entries.saturating_add(1);
            return Ok(());
        }
        if name.len() == 2 && lower_hex(name) {
            self.canonical(root, name, scratch)?;
        }
        Ok(())
    }
}
