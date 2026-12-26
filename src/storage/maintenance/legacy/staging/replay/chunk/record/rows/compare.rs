use super::super::super::super::super::{compare_ascii, validation, StagingPayloadKind};
use super::{CleanupMemory, Ordering, Source, StagingIssue, StagingRowWitness};

pub(super) fn rows(
    left: &Source<'_>,
    prior: &StagingRowWitness,
    right: &Source<'_>,
    row: &StagingRowWitness,
    memory: &CleanupMemory,
) -> Result<Ordering, StagingIssue> {
    if row.profile.kind == StagingPayloadKind::Connector {
        let from = compare_ascii(left, prior.fields[0], right, row.fields[0])?;
        let to = compare_ascii(left, prior.fields[1], right, row.fields[1])?;
        return Ok(from.then(to));
    }
    validation::compare_decoded_spans(left, prior.fields[0], right, row.fields[0], memory)
        .map_err(Into::into)
}
