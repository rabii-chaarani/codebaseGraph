use super::{Apply, FixedControlError, Retirement};
use crate::storage::locks::{created_file_nonce, RootedDirectory};
use std::fs::File;

impl Retirement {
    pub(super) fn open_receipt(
        &self,
        root: &RootedDirectory,
    ) -> Result<(RootedDirectory, File), FixedControlError> {
        let registry = root.open_directory(b".workspace-origins")?;
        if registry.identity() != self.scope.registry {
            return Err(Apply::invalid());
        }
        let receipt = registry.open_existing(&self.receipt.name)?;
        self.receipt.stamp.recheck(&receipt)?;
        if receipt.metadata()?.len() != self.receipt.length
            || created_file_nonce(&receipt)? != Some(self.receipt.nonce)
        {
            return Err(Apply::invalid());
        }
        Ok((registry, receipt))
    }
}
