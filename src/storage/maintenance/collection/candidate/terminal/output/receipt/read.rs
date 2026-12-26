mod snapshot;

use super::{Receipt, Snapshot};
use crate::storage::maintenance::collection::candidate::terminal::output::context::Context;
use crate::storage::maintenance::collection::candidate::{io, CandidateError, CandidateReport};
use std::io::Read;

impl Receipt {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn read<'a>(
        &mut self,
        bytes: &'a mut [u8; 4096],
        context: &Context<'_>,
        report: &mut CandidateReport,
    ) -> Result<Option<Snapshot<'a>>, CandidateError> {
        let count = self.file.read(bytes).map_err(io)?;
        if count != self.file.metadata().map_err(io)?.len() as usize || count < 1024 {
            return Ok(None);
        }
        self.decode_snapshot(&bytes[..count], context, report)
    }
}
