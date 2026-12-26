mod binding;
mod encode;
mod nonce;
mod prefix;

use super::Capture;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::source_birth::image::StateImage;
use {
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
};

pub(super) struct Frame {
    pub(super) image: StateImage,
    pub(super) binding: Binding,
    pub(super) final_nonce: [u8; 32],
}

pub(super) fn prepare(
    capture: &Capture,
    capsule: &SourceCreationCapsule,
) -> Result<Frame, FixedControlError> {
    let binding = binding::read(capture, capsule.template)?;
    let image = encode::image(&binding, capsule.permission)?;
    prefix::verify(&capture.state, &image)?;
    let final_nonce = nonce::committed(&capsule.permission.job, &image);
    Ok(Frame {
        image,
        binding,
        final_nonce,
    })
}
