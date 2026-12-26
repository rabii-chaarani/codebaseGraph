use super::StagingPayloadKind;

impl StagingPayloadKind {
    pub(in crate::storage::maintenance::legacy::staging) fn wire_code(self) -> u8 {
        match self {
            Self::Node => 0,
            Self::Edge => 1,
            Self::Connector => 2,
        }
    }
}
