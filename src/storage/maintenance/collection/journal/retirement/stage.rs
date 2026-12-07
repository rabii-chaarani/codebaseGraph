use super::RetirementStage;
use crate::storage::maintenance::collection::journal::CodecIssue;

impl RetirementStage {
    pub(super) fn decode(value: u8) -> Result<Self, CodecIssue> {
        Ok(match value {
            1 => Self::AppendIntent,
            2 => Self::FrameReady,
            3 => Self::Detached,
            4 => Self::PayloadGone,
            5 => Self::Done,
            6 => Self::ResetIntent,
            _ => return Err(CodecIssue::Corrupt),
        })
    }
}
