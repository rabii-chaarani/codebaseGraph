mod categories;
pub(in crate::storage::maintenance::legacy::stream) mod codec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum LegacyFrameKind {
    CacheCertificate = 1,
    AssociationCheckpoint = 2,
    StagingRows = 3,
    StagingPayload = 4,
    StagingCheckpoint = 5,
    StagingSeal = 6,
    NativeCohort = 7,
}
