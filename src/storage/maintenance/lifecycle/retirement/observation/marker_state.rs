mod disposition;
mod record;

use super::{DirectDisposition, DirectLayout, NativeError};
use std::io;
use {
    crate::storage::maintenance::lifecycle::retirement::marker::component,
    crate::storage::maintenance::lifecycle::retirement::marker::root_anchor,
};

pub(super) fn observe(layout: &DirectLayout) -> Result<DirectDisposition, NativeError> {
    let Ok(anchor) = root_anchor(layout, false) else {
        return Ok(DirectDisposition::Unknown);
    };
    let (name, key) = component(layout);
    let mut file = match anchor.open_readonly_file(&name) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(DirectDisposition::Untracked)
        }
        Err(_) => return Ok(DirectDisposition::Unknown),
    };
    let Some(record) = record::current(&anchor, layout, &mut file, key)? else {
        return Ok(DirectDisposition::Unknown);
    };
    disposition::observe(layout, record)
}
