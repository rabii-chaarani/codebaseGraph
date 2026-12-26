use crate::storage::locks::{FixedControlError as Error, FixedLockedFile};
use crate::storage::maintenance::lifecycle::ownership::callbacks;

use super::super::super::{canonical_epoch::CanonicalEpochFrame, CanonicalEpochAdvance};
use super::LocalIo;

mod controls;
mod image;

pub(super) fn advance(
    frame: CanonicalEpochFrame<'_>,
    borrowed_root: Option<&FixedLockedFile>,
    mut io: LocalIo<'_>,
    effect_entries: usize,
    validate: &mut callbacks::Validate<'_>,
    apply: &mut callbacks::Apply<'_>,
) -> Result<CanonicalEpochAdvance, Error> {
    io.grant.check()?;
    let controls = controls::pin(&frame, borrowed_root, &mut io)?;
    let (mut file, advance) = image::prepare(&frame, &mut io)?;
    validate(io.scratch, io.grant)?;
    let _written = image::write::write(&frame, &mut file, effect_entries, &mut io)?;
    apply(advance, io.grant)?;
    drop(controls);
    Ok(advance)
}
