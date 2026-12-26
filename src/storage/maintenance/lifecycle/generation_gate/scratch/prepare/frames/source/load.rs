use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::owner::OriginOwner;

use super::super::{binding, selector, slots};
use super::Source;

impl Source {
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) fn read(
        root: &RootedDirectory,
        owner: OriginOwner,
    ) -> Result<Self, NativeError> {
        let binding = binding::read(root, owner)?;
        let selector = selector::selector(root, &binding)?;
        let slots = slots::slots(root, &binding, selector.stamp)?;
        Ok(Self {
            binding,
            selector,
            slots,
        })
    }
}
