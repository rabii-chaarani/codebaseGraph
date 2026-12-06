use super::Publication;
use {
    crate::storage::maintenance::lifecycle::retirement::invalid,
    crate::storage::maintenance::lifecycle::retirement::marker::codec::record::Phase,
    crate::storage::maintenance::lifecycle::retirement::marker::codec::record::Record,
    crate::storage::maintenance::lifecycle::retirement::NativeError,
};

impl Publication {
    pub(in crate::storage::maintenance::lifecycle::retirement::rebuild) fn active_record(
        &self,
    ) -> Result<Record, NativeError> {
        let mut incarnation = [0; 32];
        getrandom::fill(&mut incarnation)
            .map_err(|_| invalid("direct_active_entropy_unavailable"))?;
        Ok(Record {
            phase: Phase::Active,
            generation: 0,
            database: self.database,
            manifest: self.manifest,
            incarnation,
        })
    }
}
