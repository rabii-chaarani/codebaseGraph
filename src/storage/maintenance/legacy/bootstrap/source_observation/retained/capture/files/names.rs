use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::Path;

pub(super) fn filename(path: &Path) -> Result<&[u8], FixedControlError> {
    path.file_name()
        .map(|name| name.as_encoded_bytes())
        .ok_or_else(|| invalid(Problem::InvalidRecord))
}
