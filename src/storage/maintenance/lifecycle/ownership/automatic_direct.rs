mod cohort;
mod epoch;
mod errors;
mod prepare;
mod verify;

pub(crate) use self::prepare::prepare_automatic_direct;

use super::REFERENCE_EPOCH_SIZE;
use {
    crate::storage::locks::FileIdentity, crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

const COHORT_FILE: &[u8] = b".use-cohort.json";

pub(crate) struct PreparedAutomaticDirect {
    destination: FileIdentity,
    artifact: FileIdentity,
    writer: FileIdentity,
    use_lock: FileIdentity,
    header: [u8; 72],
    epoch_stamp: FixedFileStamp,
    cohort_stamp: FixedFileStamp,
    epoch: [u8; REFERENCE_EPOCH_SIZE],
    read: [u8; REFERENCE_EPOCH_SIZE],
    _floor: MemoryReservation,
}
