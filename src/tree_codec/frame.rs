use super::*;
use std::io::Write;
const COMPRESSED: usize = 64 << 20;
pub(super) const RAW: usize = 128 << 20;
pub(super) fn compress(raw: &[u8]) -> Result<Vec<u8>> {
    require(raw.len() <= RAW)?;
    let mut writer = zstd_native::Encoder::new(Vec::new(), 3);
    writer.set_checksum(true)?;
    writer.set_pledged_src_size(Some(raw.len() as u64))?;
    writer.write_all(raw)?;
    let bytes = writer.finish()?;
    require(bytes.len() <= COMPRESSED)?;
    Ok(bytes)
}

pub(super) fn expand(bytes: &[u8], checksum: [u8; 32]) -> Result<Vec<u8>> {
    require(bytes.len() <= COMPRESSED && Sha256::digest(bytes)[..] == checksum)?;
    let size = validated_size(bytes)?;
    let mut raw = Vec::new();
    raw.try_reserve_exact(size).map_err(|_| invalid())?;
    raw.resize(size, 0);
    let n = zstd_native::decompress_to_slice(bytes, &mut raw).map_err(|_| invalid())?;
    require(n == raw.len())?;
    Ok(raw)
}

// Check both frame boundaries and the declared output before allocating.
fn validated_size(bytes: &[u8]) -> Result<usize> {
    let header = zstd_native::FrameHeader::parse(bytes).map_err(|_| invalid())?;
    require(bytes[4] & 31 == 4 && header.window_size <= 1 << 21)?;
    let size = header.content_size.ok_or_else(invalid)?;
    require((1..=RAW as u64).contains(&size))?;
    single_frame(&bytes[header.header_size..])?;
    Ok(size as usize)
}

// The backend accepts concatenated and skippable frames. Walk RFC 8878
// block extents before expansion and require exactly one checksum at EOF.
fn single_frame(mut bytes: &[u8]) -> Result<()> {
    loop {
        let &[a, b, c, ..] = bytes else {
            return Err(invalid());
        };
        let header = u32::from_le_bytes([a, b, c, 0]);
        let size = match (header >> 1) & 3 {
            1 => 1,
            3 => return Err(invalid()),
            _ => (header >> 3) as usize,
        };
        bytes = bytes.get(3 + size..).ok_or_else(invalid)?;
        if header & 1 != 0 {
            return require(bytes.len() == 4);
        }
    }
}
