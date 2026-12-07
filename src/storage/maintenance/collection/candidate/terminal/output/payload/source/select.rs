use super::super::super::receipt::Snapshot;
use super::Source;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::terminal::output::names::workspace_registered_metadata;
use crate::storage::maintenance::collection::candidate::CandidateError;
use crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace;

impl Source {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output::payload) fn select(
        parent: &RootedDirectory,
        snapshot: &Snapshot<'_>,
        ready: &PreparedTerminalWorkspace,
    ) -> Result<Self, CandidateError> {
        let origin = snapshot.origin;
        let mut source = Self {
            name: origin.binding.name,
            length: origin.binding.name_len,
            receipt_only: false,
            root_metadata_receipt: workspace_registered_metadata(&origin, ready),
        };
        if origin.control {
            let matched = source.select_control(parent, &origin)?;
            source.receipt_only =
                (!matched && snapshot.tail.is_empty()) || source.root_metadata_receipt;
        }
        Ok(source)
    }
}
