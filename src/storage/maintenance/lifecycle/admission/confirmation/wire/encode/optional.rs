use super::super::words::put_id;
use super::super::{FileIdentity, FixedFileStamp};

pub(super) fn stamps(out: &mut [u8; 512], stamps: [Option<FixedFileStamp>; 2]) {
    for (index, stamp) in stamps.into_iter().enumerate() {
        if let Some(stamp) = stamp {
            out[8 + index] = 1;
            let offset = 16 + index * 80;
            stamp.encode_checkpoint((&mut out[offset..offset + 80]).try_into().unwrap());
        }
    }
}

pub(super) fn caches(out: &mut [u8; 512], caches: [Option<FileIdentity>; 2]) {
    for (index, id) in caches.into_iter().enumerate() {
        if let Some(id) = id {
            out[10 + index] = 1;
            put_id(&mut out[176 + index * 16..], id);
        }
    }
}
