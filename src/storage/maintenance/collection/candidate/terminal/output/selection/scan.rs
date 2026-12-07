use super::{name, CandidateError, CandidateReport, Search};
use crate::storage::maintenance::collection::candidate::io;

impl Search<'_, '_> {
    pub(super) fn scan(
        &self,
        report: &mut CandidateReport,
    ) -> Result<Option<[u8; 64]>, CandidateError> {
        let mut scratch = [0; 4096];
        for directories in [false, true] {
            let mut selected = None;
            self.context
                .registry
                .visit_entries(&mut scratch, &mut |entry| {
                    if (self.context.cancel)() {
                        return Err(std::io::ErrorKind::Interrupted.into());
                    }
                    if name::earlier(entry, selected.as_ref())
                        && self.compatible_receipt(entry, directories, report)?
                    {
                        selected = Some(entry.try_into().unwrap());
                    }
                    Ok(())
                })
                .map_err(io)?;
            if selected.is_some() {
                return Ok(selected);
            }
        }
        Ok(None)
    }
}
