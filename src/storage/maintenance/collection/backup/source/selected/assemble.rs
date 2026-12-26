use super::{proof::Verified, request::BackupSource, PreparedBackup, ReferenceEpoch};
use crate::storage::maintenance::collection::backup::{BackupPlan, MemoryReservation};

pub(super) fn prepared(
    source: BackupSource,
    expected: &ReferenceEpoch,
    verified: Verified,
    floor: MemoryReservation,
) -> PreparedBackup {
    let plan = BackupPlan {
        address: source.address,
        root: verified.root.identity(),
        shard: verified.cache.shard.identity(),
        source: verified.cache.source.identity(),
        payload: verified.payload.stamp,
        payload_sha256: verified.payload.digest,
        source_epoch: expected.counter(),
    };
    PreparedBackup {
        association: source.association,
        _database: source.database,
        _manifest: source.manifest,
        _root: verified.root,
        _shard: verified.cache.shard,
        _source: verified.cache.source,
        _payload: verified.payload.file,
        plan,
        _floor: floor,
    }
}
