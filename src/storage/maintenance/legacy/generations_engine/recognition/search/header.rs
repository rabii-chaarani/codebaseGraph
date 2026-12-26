use super::{Body, File, FixedControlError, FixedFileStamp};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use std::io::{Read, Seek, SeekFrom};

const FORMATS: [(&[u8; 8], Body); 5] = [
    (b"CBGLX001", Body::Lexicon),
    (b"CBGPS001", Body::Postings),
    (b"CBGDL001", Body::Lengths),
    (b"CBGDC001", Body::Documents),
    (b"CBGDO001", Body::Offsets),
];

pub(super) fn read(
    index: u16,
    file: &mut File,
    stamp: FixedFileStamp,
) -> Result<(Body, u64), FixedControlError> {
    let format = index
        .checked_sub(7)
        .and_then(|index| FORMATS.get(usize::from(index)));
    let (magic, body) = format.copied().ok_or_else(invalid)?;
    file.seek(SeekFrom::Start(0))?;
    let mut actual = [0; 8];
    file.read_exact(&mut actual)?;
    if &actual != magic {
        return Err(invalid());
    }
    let remaining = stamp.len().checked_sub(8).ok_or_else(invalid)?;
    Ok((body, remaining))
}
