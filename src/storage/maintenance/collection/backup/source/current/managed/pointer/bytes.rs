use std::fs::File;
use std::io::{self, Read};

pub(super) fn read(pointer: &mut File, wire: &mut [u8; 1024]) -> io::Result<usize> {
    let mut filled = 0;
    loop {
        let count = pointer.read(&mut wire[filled..])?;
        if count == 0 {
            return Ok(filled);
        }
        filled += count;
        if filled == wire.len() {
            return Ok(filled);
        }
    }
}
