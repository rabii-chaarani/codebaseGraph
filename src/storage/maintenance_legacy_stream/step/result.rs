mod outcome;

pub(super) use outcome::Outcome;

use crate::storage::maintenance_legacy_stream::protocol::header::record::LegacyStreamHeader;

pub(crate) enum CommittedLegacyStreamStep {
    Intent(LegacyStreamHeader),
    Data(LegacyStreamHeader),
    Checkpoint {
        header: LegacyStreamHeader,
        ack: [u8; 32],
    },
    Done(LegacyStreamHeader),
    Reset,
}
