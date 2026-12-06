use super::super::{check_range, NativeHeader43Facts, NativePageRange, NativeUnknown};
use super::HEADER_BYTES;

pub(super) fn decode(
    bytes: &[u8; HEADER_BYTES],
    available_pages: u64,
) -> Result<NativeHeader43Facts, NativeUnknown> {
    if &bytes[..4] != b"LBUG"
        || u64::from_le_bytes(bytes[4..12].try_into().unwrap()) != 43
        || bytes[44] != 2
    {
        return Err(NativeUnknown::UnsupportedLayout);
    }
    let catalog = page_range(bytes, 12);
    let metadata = page_range(bytes, 20);
    check_range(catalog, available_pages)?;
    check_range(metadata, available_pages)?;
    let data_file_pages = word(bytes, 45);
    if u64::from(data_file_pages) > available_pages {
        return Err(NativeUnknown::InvalidRange);
    }
    Ok(NativeHeader43Facts {
        catalog,
        metadata,
        database_id: bytes[28..44].try_into().unwrap(),
        data_file_pages,
        available_pages,
    })
}

fn page_range(bytes: &[u8; HEADER_BYTES], start: usize) -> NativePageRange {
    NativePageRange {
        start: word(bytes, start),
        count: word(bytes, start + 4),
    }
}

fn word(bytes: &[u8; HEADER_BYTES], start: usize) -> u32 {
    u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap())
}
