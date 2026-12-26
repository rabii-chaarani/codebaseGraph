mod file_support;
mod value;

use super::super::super::super::super::StagingPayloadKind;
use super::{CleanupMemory, KeyEncoding, Source, Span, StagingRowWitness, ValidationIssue};

pub(super) enum Projection {
    Field(Span, KeyEncoding),
    Support([u8; 64], usize),
}

pub(super) fn prepare(
    source: &Source<'_>,
    row: &StagingRowWitness,
    field: Option<u8>,
    root_id: &[u8],
    memory: &CleanupMemory,
) -> Result<Projection, ValidationIssue> {
    let Some(field) = field else {
        return file_support::id(source, row, root_id, memory);
    };
    let span = *row
        .fields
        .get(usize::from(field))
        .ok_or(ValidationIssue::Schema)?;
    let encoding = if row.profile.kind == StagingPayloadKind::Connector {
        KeyEncoding::NativeUtf8
    } else {
        KeyEncoding::JsonDecoded
    };
    Ok(Projection::Field(span, encoding))
}
