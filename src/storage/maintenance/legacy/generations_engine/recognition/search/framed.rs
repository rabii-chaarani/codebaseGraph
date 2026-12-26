use super::{CleanupMemory, File, FixedControlError};

mod buffer;
mod document;
mod lexicon;
mod record;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Lexicon,
    Documents,
}

pub(super) fn validate(
    file: &mut File,
    mut remaining: u64,
    memory: &CleanupMemory,
    kind: Kind,
) -> Result<(), FixedControlError> {
    let mut previous = buffer::reserve(memory)?;
    let mut lexicon = lexicon::start();
    let mut scratch = buffer::reserve(memory)?;
    while remaining != 0 {
        let bytes = record::read(file, &mut remaining, scratch.as_mut_slice())?;
        match kind {
            Kind::Lexicon => lexicon::validate(
                &mut lexicon,
                file,
                &mut remaining,
                previous.as_mut_slice(),
                bytes,
            )?,
            Kind::Documents => document::validate(bytes, memory)?,
        }
    }
    Ok(())
}
