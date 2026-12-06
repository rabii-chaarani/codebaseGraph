use crate::storage::locks::FileIdentity;

use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::name::FINAL_NAME;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::name::ORIGIN_NAME;

mod inspect;

pub(super) use inspect::inspect;

pub(super) type ControlledNames<'a> = [(&'a [u8], Option<FileIdentity>); 7];

pub(super) fn controlled<'a>(
    resource: &'a [u8; 83],
    manifest: &'a [u8; 83],
    ids: [Option<FileIdentity>; 7],
) -> ControlledNames<'a> {
    [
        (ORIGIN_NAME, ids[0]),
        (FINAL_NAME, ids[1]),
        (b"lease.lock", ids[2]),
        (b".database-use-family.lock", ids[3]),
        (resource, ids[4]),
        (manifest, ids[5]),
        (b"graph.ldb.lock", ids[6]),
    ]
}
