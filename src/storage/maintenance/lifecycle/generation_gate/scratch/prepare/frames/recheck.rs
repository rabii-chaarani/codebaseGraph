use crate::error::NativeError;
use crate::storage::layout::generation::file_evidence::recheck::recheck as recheck_stamp;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::images::START_DATA;

use super::{binding::BoundBinding, source::Source, Selector, Slots};

pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) fn verify(
    root: &RootedDirectory,
    binding: &BoundBinding,
    selector: &Selector,
    slots: &Slots,
) -> Result<(), NativeError> {
    recheck_stamp(binding.stamp, &binding.file)?;
    recheck_stamp(selector.stamp, &selector.file)?;
    for (stamp, name) in slots.stamps.iter().zip(START_DATA) {
        recheck_stamp(*stamp, &root.open_readonly_file(name)?)?;
    }
    Ok(())
}

impl Source {
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) fn recheck(
        &self,
        root: &RootedDirectory,
    ) -> Result<(), NativeError> {
        verify(root, &self.binding, &self.selector, &self.slots)
    }
}

impl Source {
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) fn stamps(
        &self,
    ) -> [FixedFileStamp; 4] {
        [
            self.binding.stamp,
            self.selector.stamp,
            self.slots.stamps[0],
            self.slots.stamps[1],
        ]
    }
}
