use super::super::super::native::prepare_native_work;
use super::super::{LegacyPreparationState, Preparation};
use super::Request;
use crate::storage::maintenance::legacy::generations_engine::LegacyNativeScope;

impl Request<'_> {
    pub(in crate::storage::maintenance::legacy::engine::dispatch) fn native(
        &self,
        state: &mut LegacyPreparationState,
        mode: LegacyNativeScope,
    ) -> Preparation {
        prepare_native_work(
            self.target,
            self.binding,
            self.domain,
            self.expected,
            state,
            mode,
            self.memory,
            self.cancel,
        )
    }
}
