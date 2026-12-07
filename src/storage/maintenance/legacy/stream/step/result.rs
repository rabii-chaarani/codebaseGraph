mod outcome;

pub(super) use outcome::Outcome;

use crate::storage::maintenance::legacy::stream::protocol::header::record::LegacyStreamHeader;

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

impl Outcome {
    pub(super) fn committed(self, header: Option<LegacyStreamHeader>) -> CommittedLegacyStreamStep {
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
                    ack: header.state.checkpoint.ack,
                }
            }
        }
    }
}
