mod cursor;

use super::control::Input;
use crate::storage::locks::{FixedControlError, FixedControlProblem};
use {
    crate::storage::maintenance::legacy::stream::protocol::header::record::LegacyStreamHeader,
    crate::storage::maintenance::legacy::stream::protocol::state,
    crate::storage::maintenance::legacy::stream::step::action::InitialStream,
};

impl Input<'_> {
    pub(super) fn read_or_start(
        &self,
        initial: Option<&InitialStream>,
    ) -> Result<LegacyStreamHeader, FixedControlError> {
        let payload = self.metadata.payload();
        let Some(initial) = initial else {
            return LegacyStreamHeader::decode(payload.ok_or(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ))?);
        };
        cursor::require_empty(
            self.metadata.stream_len(),
            payload,
            self.scope,
            &initial.cursor,
        )?;
        Ok(LegacyStreamHeader {
            cursor: initial.cursor,
            state: state::start(initial.identity),
        })
    }
}
