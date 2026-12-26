mod field;
mod metadata;
mod row;
mod token;
#[cfg(test)]
mod validate;

use super::{CleanupMemory, MaintenanceJsonReader, Sequential, Source};

#[cfg(test)]
pub(crate) use validate::validate_staging_payload;

pub(super) struct Scanner<'a> {
    pub(in crate::storage::maintenance::legacy::staging) source: &'a Source<'a>,
    pub(in crate::storage::maintenance::legacy::staging) reader:
        MaintenanceJsonReader<Sequential<'a>>,
    pub(in crate::storage::maintenance::legacy::staging) memory: &'a CleanupMemory,
    pub(in crate::storage::maintenance::legacy::staging) cancel: &'a dyn Fn() -> bool,
    pub(in crate::storage::maintenance::legacy::staging) adjustment: Option<u64>,
}
