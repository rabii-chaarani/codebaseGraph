use crate::error::NativeError;

use super::super::invalid;

mod parent;
use super::DatabaseUseLease;

impl DatabaseUseLease {
    pub(in crate::storage::maintenance::lifecycle::ownership) fn revalidate(
        &self,
    ) -> Result<(), NativeError> {
        if !parent::matches(self)? || !self.family.is_current()? || !self.lock.is_current()? {
            return Err(invalid("database_parent_incarnation_changed"));
        }
        Ok(())
    }
}
