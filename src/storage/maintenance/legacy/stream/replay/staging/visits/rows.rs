mod emit;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::stream::replay::staging::visits::Visits;
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::record::LegacyStreamFrame,
    crate::storage::maintenance::legacy::stream::protocol::position::StreamPosition,
};

pub(super) fn replay(
    visits: &mut Visits<'_, '_>,
    boundary: StreamPosition,
) -> Result<StreamPosition, FixedControlError> {
    let end = boundary.offset;
    let mut cursor = visits.start;
    while cursor.offset < end {
        let frame = LegacyStreamFrame::read(visits.metadata, cursor.offset, end, visits.memory)?;
        cursor.verify(visits.context, frame.link())?;
        emit::rows(visits, frame.content())?;
        cursor.advance(frame.link())?;
    }
    cursor.require_complete(boundary)?;
    Ok(cursor)
}
