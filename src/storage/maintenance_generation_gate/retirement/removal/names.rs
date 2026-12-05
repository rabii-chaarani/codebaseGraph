use crate::storage::locks::FileIdentity;

use crate::storage::maintenance_generation_gate::receipts::evidence::RemovalEvidence;
use crate::storage::maintenance_generation_gate::receipts::final_record::format::FINAL_NAME;
use crate::storage::maintenance_generation_gate::receipts::origin::format::ORIGIN_NAME;

mod inspect;

pub(super) use inspect::inspect;

pub(super) type ControlledNames<'a> = [(&'a [u8], Option<FileIdentity>); 7];

pub(super) fn controlled<'a>(
    resource: &'a [u8; 83],
    manifest: &'a [u8; 83],
    evidence: RemovalEvidence<'_>,
) -> ControlledNames<'a> {
    let origin = evidence.origin;
    [
        (ORIGIN_NAME, Some(origin.receipt)),
        (FINAL_NAME, Some(evidence.final_record.receipt)),
        (b"lease.lock", Some(origin.lease)),
        (b".database-use-family.lock", Some(origin.family)),
        (resource, Some(origin.resource)),
        (manifest, Some(origin.manifest_resource)),
        (b"graph.ldb.lock", origin.native_lock),
    ]
}
