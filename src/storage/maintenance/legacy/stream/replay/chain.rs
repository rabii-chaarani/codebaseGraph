mod cursor;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::stream::protocol::header::extent::StreamExtent;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::record::LegacyStreamFrame,
    crate::storage::maintenance::legacy::stream::protocol::frame::view::link::FrameLink,
    crate::storage::maintenance::legacy::stream::protocol::frame::view::payload::FramePayload,
};

use crate::storage::maintenance::legacy::stream::protocol::position::StreamPosition;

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

pub(in crate::storage::maintenance::legacy::stream) fn validate_prefix(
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
