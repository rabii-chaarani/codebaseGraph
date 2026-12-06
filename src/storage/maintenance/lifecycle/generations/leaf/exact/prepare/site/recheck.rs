use crate::error::NativeError;
use crate::storage::layout::managed::current::read_current;

use super::Site;

impl Site {
    pub(in crate::storage::maintenance::lifecycle::generations::leaf::exact::prepare) fn current_unchanged(
        &self,
    ) -> Result<bool, NativeError> {
        Ok(read_current(&self.root)?.2 == self.current)
    }
}
