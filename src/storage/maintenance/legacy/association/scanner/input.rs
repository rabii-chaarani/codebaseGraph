use crate::storage::maintenance::{
    collection::{budget::CleanupMemory, json::MaintenanceJsonReader},
    inspection::validation::{ByteSource, Span},
    legacy::association::{LegacyIssue, Scanner, Window},
};

impl<'a> Scanner<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn new(
        source: &'a dyn ByteSource,
        range: Span,
        memory: &'a CleanupMemory,
        cancel: &'a dyn Fn() -> bool,
    ) -> Result<Self, LegacyIssue> {
        Ok(Self {
            source,
            reader: MaintenanceJsonReader::new(
                Window {
                    source: super::super::WindowSource::Logical(source),
                    at: range.start,
                    end: range.end,
                    prefix: false,
                },
                memory,
            )?,
            memory,
            cancel,
            base: range.start,
        })
    }
}
