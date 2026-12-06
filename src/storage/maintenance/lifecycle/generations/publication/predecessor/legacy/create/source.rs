use crate::error::NativeError;
use crate::storage::layout::generation::file_evidence::stamp::stamp;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LegacyClosedFile;

pub(super) fn read(old: &RootedDirectory) -> Result<[LegacyClosedFile; 2], NativeError> {
    let database = stamp(&old.open_readonly_file(b"graph.ldb")?)?;
    let manifest = stamp(&old.open_readonly_file(b"manifest.json")?)?;
    Ok([saved(database), saved(manifest)])
}

fn saved(source: FixedFileStamp) -> LegacyClosedFile {
    LegacyClosedFile {
        id: source.identity(),
        len: source.len(),
        stamp_digest: source.binding_digest(),
    }
}
