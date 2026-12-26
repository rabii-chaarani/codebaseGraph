use super::{io, lower_hex, RootedDirectory, Visit, WorkCategory};
use crate::storage::maintenance::CursorAddress;

impl Visit<'_> {
    pub(super) fn canonical(
        &mut self,
        root: &RootedDirectory,
        prefix: &[u8],
        scratch: &mut [u8; 4096],
    ) -> io::Result<()> {
        let Ok(directory) = root.open_directory_readonly(prefix) else {
            self.unknown();
            return Ok(());
        };
        directory.visit_entries(scratch, &mut |name| {
            if (self.cancel)() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            self.report.inspected_entries = self.report.inspected_entries.saturating_add(1);
            self.check_name(prefix, name);
            Ok(())
        })
    }

    fn check_name(&mut self, prefix: &[u8], name: &[u8]) {
        if name.len() == 64 && lower_hex(name) && &name[..2] == prefix {
            if self
                .category
                .is_none_or(|category| category == WorkCategory::Canonical)
            {
                self.select.observe(
                    WorkCategory::Canonical,
                    CursorAddress::from_short(name.try_into().unwrap()),
                );
            }
        } else {
            self.unknown();
        }
    }

    fn unknown(&mut self) {
        self.report.unknown = true;
        self.report.reasons |= 1;
    }
}
