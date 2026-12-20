use std::fs::File;

use crate::storage::{locks, maintenance::lifecycle::controls::PublisherBinding};

use super::super::super::transport::names::{DATA, SELECTOR};

mod read_binding;
mod verify;

pub(super) struct ControlFiles {
    pub(super) binding: PublisherBinding,
    pub(super) binding_file: File,
    pub(super) selector: File,
    pub(super) slots: [File; 2],
}

pub(super) fn open(
    root: &locks::RootedDirectory,
    scope: (
        locks::FileIdentity,
        locks::FileIdentity,
        [u8; 32],
        locks::FileIdentity,
    ),
    startup: locks::FileIdentity,
) -> Result<ControlFiles, locks::FixedControlError> {
    let (binding_file, binding) = read_binding::read(root, scope, startup)?;
    let selector = root.open_readonly_file(SELECTOR)?;
    let slots = [
        root.open_readonly_file(DATA[0])?,
        root.open_readonly_file(DATA[1])?,
    ];
    verify::unchanged(&binding, &selector, &slots)?;
    Ok(ControlFiles {
        binding,
        binding_file,
        selector,
        slots,
    })
}
