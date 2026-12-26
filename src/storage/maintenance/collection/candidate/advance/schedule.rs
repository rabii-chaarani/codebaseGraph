mod error;

use super::super::Work;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};
use crate::storage::maintenance::lifecycle::admission::with_private_metadata;

pub(super) fn publish<'a>(
    work: &'a mut Work,
    grant: &mut MutationGrant,
    report: &mut CandidateReport,
) -> Result<Option<&'a mut Work>, CandidateError> {
    let Work::Scheduled {
        metadata,
        update,
        inner,
    } = work
    else {
        return Ok(Some(work));
    };
    let result =
        with_private_metadata(metadata, grant, update.effects(), &mut |mutation, grant| {
            mutation.publish_control(update, grant)
        });
    match result {
        Ok(()) => Ok(Some(inner)),
        Err(error) => error::reject(error, report).map(|()| None),
    }
}
