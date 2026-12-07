use super::{FixedLockedFile, Held};
use std::fs::File;

impl Held<'_> {
    pub(in crate::storage::maintenance::lifecycle::admission::metadata::acquire) fn guard(
        &self,
    ) -> &FixedLockedFile {
        match self {
            Held::Owned(held) => held,
            Held::Borrowed(held) => held,
        }
    }

    pub(in crate::storage::maintenance::lifecycle::admission::metadata::acquire) fn file(
        &self,
    ) -> &File {
        self.guard().file()
    }
}
