mod cursor;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::protocol::frame::{
    record::LegacyStreamFrame,
    view::{link::FrameLink, payload::FramePayload},
};
use crate::storage::maintenance_legacy_stream::protocol::header::extent::StreamExtent;

use crate::storage::maintenance_legacy_stream::protocol::position::StreamPosition;

pub(super) type FrameVisitor<'a> =
    dyn FnMut(u64, FrameLink, FramePayload<'_>) -> Result<(), FixedControlError> + 'a;

pub(super) fn scan(
    metadata: &PreparedPrivateMetadata,
    context: [u8; 32],
    committed: StreamPosition,
    memory: &CleanupMemory,
    emit: &mut FrameVisitor<'_>,
) -> Result<(), FixedControlError> {
    let end = committed.offset;
    let mut cursor = StreamPosition::default();
    while cursor.offset < end {
        let frame = LegacyStreamFrame::read(metadata, cursor.offset, end, memory)?;
        let link = frame.link();
        cursor.verify(context, link)?;
        emit(cursor.offset, link, frame.content())?;
        cursor.advance(link)?;
    }
    cursor.require_complete(committed)
}

pub(in crate::storage::maintenance_legacy_stream) fn validate_prefix(
    metadata: &PreparedPrivateMetadata,
    context: [u8; 32],
    extent: StreamExtent,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if !extent.fully_committed() {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    scan(
        metadata,
        context,
        extent.committed,
        memory,
        &mut |_, _, _| Ok(()),
    )
}
