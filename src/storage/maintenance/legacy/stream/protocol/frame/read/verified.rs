use crate::storage::{
    locks::{FixedControlError, FixedControlProblem},
    maintenance::legacy::stream::protocol::{
        frame::{
            geometry::{FRAME_FOOTER, FRAME_PREFIX},
            view::{
                link::FrameLink,
                payload::{self, FramePayload},
            },
        },
        wire::{checksum::checked, integer::num},
    },
};

pub(super) fn facts<'a>(
    wire: &'a [u8],
    prefix: &[u8; FRAME_PREFIX],
) -> Result<(FramePayload<'a>, FrameLink), FixedControlError> {
    if !checked(wire) || &wire[..FRAME_PREFIX] != prefix {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    let digest_start = wire.len() - FRAME_FOOTER;
    let payload = payload::checked(wire[8], &wire[FRAME_PREFIX..digest_start])?;
    let link = FrameLink {
        sequence: num(&wire[48..]),
        context: wire[16..48].try_into().unwrap(),
        previous: wire[64..96].try_into().unwrap(),
        digest: wire[digest_start..].try_into().unwrap(),
        length: wire.len() as u64,
    };
    Ok((payload, link))
}
