mod select;

use super::super::staging_job;
use super::{LegacyPreparationState, Preparation, Request};
use crate::storage::maintenance::legacy::generations_engine::{
    prepare_root_cohort_boxed, LegacyNativeScope,
};

impl Request<'_> {
    pub(super) fn dispatch(&self, state: &mut LegacyPreparationState) -> Preparation {
        if (self.cancel)() {
            return Ok(None);
        }
        let cohort = prepare_root_cohort_boxed(self.target, self.binding, self.memory)?;
        let observed = select::observe(self)?;
        if let Some(mode) = observed.native_mode(self.target) {
            return self.native(state, mode);
        }
        if let Some(cohort) = cohort {
            if let Some(work) = staging_job::prepare(self, state, cohort)? {
                return Ok(Some(work));
            }
        }
        self.native(state, LegacyNativeScope::DefaultDirect)
    }
}
