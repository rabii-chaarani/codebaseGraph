use super::{NativeUnknown, WitnessKey};
use crate::storage::maintenance::inspection::native_projection::NativeStringLocator;
use crate::storage::maintenance::legacy::association::Span;

pub(super) fn key(
    index: usize,
    locator: NativeStringLocator,
    canonical: Option<Span>,
) -> Result<WitnessKey, NativeUnknown> {
    let json = index == 4;
    let span = if json {
        canonical.ok_or(NativeUnknown::UnsupportedLayout)?
    } else {
        Span {
            start: 0,
            end: locator.length,
        }
    };
    Ok(WitnessKey::Native {
        locator,
        span,
        json,
    })
}
