use super::super::{CommittedLegacyStreamStep, LegacyStreamHeader};
use super::Outcome;

impl Outcome {
    pub(in crate::storage::maintenance_legacy_stream::step) fn committed(
        self,
        header: Option<LegacyStreamHeader>,
    ) -> CommittedLegacyStreamStep {
        use CommittedLegacyStreamStep as Step;
        match self {
            Self::Reset => Step::Reset,
            Self::Data => Step::Data(header.unwrap()),
            Self::Intent => Step::Intent(header.unwrap()),
            Self::Done => Step::Done(header.unwrap()),
            Self::Checkpoint => {
                let header = header.unwrap();
                Step::Checkpoint {
                    header,
                    ack: header.checkpoint.ack,
                }
            }
        }
    }
}
