use std::fs::File;

use super::Opened;

impl Opened<'_> {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate::transport::run::write) fn file(
        &self,
    ) -> &File {
        match self {
            Self::Selector(file) => file,
            Self::Data(file) => file,
        }
    }
}
