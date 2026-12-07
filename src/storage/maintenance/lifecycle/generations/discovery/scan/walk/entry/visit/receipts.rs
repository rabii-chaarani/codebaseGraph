use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::read::read_final;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::read::read_origin;

pub(super) fn verify(
    directory: &RootedDirectory,
    managed: FileIdentity,
    scope: RootOriginBinding,
    generation: &[u8; 128],
    len: usize,
) -> Option<()> {
    let (origin, bytes, _) = read_origin(directory, managed).ok()?;
    if &origin.generation != generation
        || usize::from(origin.generation_len) != len
        || origin.scope != scope
    {
        return None;
    }
    read_final(directory, origin.final_source(), &bytes)
        .ok()
        .map(|_| ())
}
