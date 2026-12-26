mod address;
mod budgets;
mod exclusion;
mod publish;
mod target;

use crate::error::NativeError;
use address::SourceAddress;
use std::path::Path;
use {crate::storage::locks::FixedControlError, crate::storage::locks::WriterLease};

pub(crate) fn reactivate_legacy_source(
    database: &Path,
    manifest: &Path,
    writer: &WriterLease,
) -> Result<(), NativeError> {
    let Some(address) = SourceAddress::new(database, manifest) else {
        return Ok(());
    };
    run(address, writer).map_err(|error| match error {
        FixedControlError::Io(error) => NativeError::Io(error),
        _ => NativeError::InvalidInput(
            "legacy Direct source is busy, changed, or requires retirement recovery".into(),
        ),
    })
}

fn run(address: SourceAddress<'_>, writer: &WriterLease) -> Result<(), FixedControlError> {
    let memory = budgets::memory()?;
    let _floor = budgets::charge_paths(&memory, &address)?;
    let mut scratch = budgets::scratch(&memory)?;
    let Some(target) = target::open(&address, &mut scratch)? else {
        return Ok(());
    };
    let _writer_file = exclusion::require_writer(&address, writer, &mut scratch)?;
    publish::reactivate(&address, &target, &mut scratch)
}
