use super::LegacyClosedVersion;
use {
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::Record,
};

impl LegacyClosedVersion {
    pub(in crate::storage::maintenance::legacy::bootstrap) fn from_records(
        binding: &Binding,
        record: &Record,
    ) -> Self {
        Self {
            root: binding.root,
            state: binding.state,
            gate: binding.gate,
            nonce: binding.nonce,
            version: record.version,
            job: record.job,
            phase: record.phase,
            member: record.member,
            database: record.database,
            manifest: record.manifest,
            cache: record.cache,
        }
    }
}
