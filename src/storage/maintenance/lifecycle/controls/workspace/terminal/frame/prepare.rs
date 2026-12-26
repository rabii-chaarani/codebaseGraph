use super::super::FixedControlError;
use super::{files::FrameFiles, Entry, TerminalScopeFrame};
use crate::storage::locks::FixedControlScratch;
use std::path::Path;

mod metadata;
mod namespace;
mod publication;

impl TerminalScopeFrame {
    pub(in super::super) fn prepare(
        root: &Path,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, FixedControlError> {
        let files = FrameFiles::capture(root, scratch)?;
        let namespace = namespace::observe(root, &files, scratch)?;
        let binding_file = files.open(Entry::Publisher, scratch)?;
        let control = publication::read(&binding_file, &namespace.scope, &files, scratch)?;
        metadata::verify(root, namespace.scope.root, &control)?;
        files.recheck_present(scratch)?;
        Ok(Self {
            root: root.to_owned(),
            parent: namespace.parent.to_owned(),
            scope: namespace.scope,
            control,
            files,
            barrier_directory: namespace.barrier_directory,
            _pin: namespace.directory.pin_handle()?,
        })
    }
}
