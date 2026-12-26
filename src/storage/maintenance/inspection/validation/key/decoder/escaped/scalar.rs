use super::{ByteSource, SpanReader, ValidationIssue};

mod pair;
mod units;

pub(super) fn read<S: ByteSource + ?Sized>(
    raw: &mut SpanReader<'_, S>,
) -> Result<char, ValidationIssue> {
    let first = units::read(raw)?;
    let value = if (0xd800..=0xdbff).contains(&first) {
        let low = pair::low(raw)?;
        0x10000 + ((first - 0xd800) << 10) + low - 0xdc00
    } else {
        first
    };
    char::from_u32(value).ok_or(ValidationIssue::NonProducer)
}
