use super::{layout, page_count, HEADER_BYTES};
use std::{
    fs::File,
    io::{self, Read},
};

/// Compare only the identity fields of the pinned storage43 files.
/// This does not authenticate the WAL, replay it or establish ownership.
pub(crate) fn matches_checkpoint(db: &mut File, wal: &mut File) -> io::Result<bool> {
    let mut bytes = [0; HEADER_BYTES];
    db.read_exact(&mut bytes)?;
    let Ok(header) = page_count(db.metadata()?.len()).and_then(|n| layout::decode(&bytes, n))
    else {
        return Ok(false);
    };
    // Ladybug 0.19.0 WAL::writeHeader writes UUID, checksum mode and
    // the checked writer's eight-byte object trailer.
    let mut frame = [0; 25];
    wal.read_exact(&mut frame)?;
    Ok(frame[16] == 1 && header.database_id != [0; 16] && frame[..16] == header.database_id)
}
