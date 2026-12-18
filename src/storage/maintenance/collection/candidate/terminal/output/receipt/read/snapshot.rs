mod split;
use super::{Receipt, Snapshot};
use crate::storage::locks::created_file_nonce;
use crate::storage::maintenance::collection::candidate::terminal::output::context::Context;
use crate::storage::maintenance::collection::candidate::terminal::output::receipt;
use crate::storage::maintenance::collection::candidate::terminal::scope::workspace_scope_matches;
use crate::storage::maintenance::collection::candidate::{io, CandidateError, CandidateReport};

impl Receipt {
    pub(super) fn decode_snapshot<'a>(
        &self,
        bytes: &'a [u8],
        context: &Context<'_>,
        report: &mut CandidateReport,
    ) -> Result<Option<Snapshot<'a>>, CandidateError> {
        let origin =
            match receipt::decode(&bytes[..1024], self.stamp.identity(), None, context.memory) {
                Ok(fact) if workspace_scope_matches(&fact, context.scope) => fact,
                _ => {
                    report.unknown = true;
                    return Ok(None);
                }
            };
        let expected_nonce = receipt::nonce(&origin);
        if created_file_nonce(&self.file).map_err(io)? != Some(expected_nonce) {
            report.unknown = true;
            return Ok(None);
        }
        let (prefix, tail) = split::prefix_and_tail(bytes);
        Ok(Some(Snapshot {
            origin,
            stamp: self.stamp,
            nonce: expected_nonce,
            prefix,
            tail,
        }))
    }
}
