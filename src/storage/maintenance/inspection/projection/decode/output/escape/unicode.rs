use super::{ProjectionFailure, StringReader};

pub(super) fn read_character(reader: &mut StringReader<'_>) -> Result<char, ProjectionFailure> {
    let mut point = reader.hex4()?;
    if (0xd800..=0xdbff).contains(&point) {
        if reader.byte()? != b'\\' || reader.byte()? != b'u' {
            return Err(ProjectionFailure::InvalidString);
        }
        let low = reader.hex4()?;
        if !(0xdc00..=0xdfff).contains(&low) {
            return Err(ProjectionFailure::InvalidString);
        }
        point = 0x10000 + ((point - 0xd800) << 10) + (low - 0xdc00);
    }
    char::from_u32(point).ok_or(ProjectionFailure::InvalidString)
}
