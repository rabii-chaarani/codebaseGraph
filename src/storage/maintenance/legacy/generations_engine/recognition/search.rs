use super::{CleanupMemory, File, FixedControlError, FixedFileStamp};

mod framed;
mod header;
mod offsets;
mod rows;

#[derive(Clone, Copy)]
enum Body {
    Lexicon,
    Postings,
    Lengths,
    Documents,
    Offsets,
}

#[inline(never)]
pub(in super::super) fn recognize_search(
    index: u16,
    file: &mut File,
    stamp: FixedFileStamp,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let (body, remaining) = header::read(index, file, stamp)?;
    match body {
        Body::Lexicon => framed::validate(file, remaining, memory, framed::Kind::Lexicon),
        Body::Postings => rows::postings(file, remaining),
        Body::Lengths => rows::lengths(file, remaining),
        Body::Documents => framed::validate(file, remaining, memory, framed::Kind::Documents),
        Body::Offsets => offsets::validate(file, remaining),
    }
}
