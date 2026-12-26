use super::super::super::super::super::super::{admission, FixedControlKind, FixedFileStamp};
use super::{Active, CandidateError, File, LeafAction, Work};

impl Active<'_> {
    pub(super) fn with_checked_payload(
        self,
        payload: File,
        nonce: [u8; 32],
        action: LeafAction,
    ) -> Result<Option<Work>, CandidateError> {
        let stamp = FixedFileStamp::capture(&payload, FixedControlKind::File).map_err(admission)?;
        Ok(Some(self.resumed.apply_leaf(
            payload,
            stamp,
            self.stream_stamp,
            Some(nonce),
            action,
        )))
    }
}
