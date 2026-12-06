use std::fs::File;
use std::io;

use crate::storage::maintenance::collection::json::MaintenanceJsonReader;

use super::Walker;

mod facts;
mod index;
mod values;

use facts::Facts;

pub(super) use index::KeyIndex;

impl Walker<'_> {
    pub(in crate::storage::inventory::measurement) fn scan_references(
        &mut self,
        file: File,
    ) -> io::Result<()> {
        let result = scan(file, self.memory, self.cancel, &mut self.references);
        self.measurement.resource_limited |= self.references.limited;
        self.measurement.references_complete = result.as_ref().is_ok_and(|complete| *complete);
        result.map(|_| ())
    }
}

fn scan(
    file: File,
    memory: &crate::storage::maintenance::collection::budget::CleanupMemory,
    cancel: &dyn Fn() -> bool,
    keys: &mut KeyIndex,
) -> io::Result<bool> {
    let source = file.try_clone()?;
    let mut reader =
        MaintenanceJsonReader::new(file, memory).map_err(|_| io::ErrorKind::InvalidData)?;
    let mut facts = Facts::new();
    while let Some(token) = reader
        .next_token()
        .map_err(|_| io::ErrorKind::InvalidData)?
    {
        if cancel() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        facts.observe(token, &source, keys);
    }
    reader.finish().map_err(|_| io::ErrorKind::InvalidData)?;
    Ok(facts.complete())
}
