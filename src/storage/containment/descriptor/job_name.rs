use crate::storage::containment::BuildDescriptorV2;

pub(crate) fn windows_job_name(d: &BuildDescriptorV2) -> Result<String, String> {
    if d.build_id.len() != 64 || !d.build_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("containment_unknown: invalid Windows job identity".into());
    }
    // Kernel object names are diagnostic identifiers, never control capabilities.
    // build_id is independently random; nonce remains private to guardian control.
    Ok(format!("Global\\codebase-graph-v2-{}", d.build_id))
}

#[cfg(windows)]
pub(super) fn terminated_job_name(name: &str) -> Vec<u16> {
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt};

    OsStr::new(name).encode_wide().chain(Some(0)).collect()
}
