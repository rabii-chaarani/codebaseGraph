use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::collection::json::MaintenanceJsonReader;
use crate::storage::maintenance::inspection::validation::ByteSource;
use crate::storage::maintenance::inspection::validation::Span;
use crate::storage::maintenance::legacy::association::LegacyIssue;
use crate::storage::maintenance::legacy::association::Scanner;
use crate::storage::maintenance::legacy::association::Window;
use std::fs::File;

impl<'a> Scanner<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn new(
        file: &'a File,
        source: &'a dyn ByteSource,
        range: Span,
        memory: &'a CleanupMemory,
        cancel: &'a dyn Fn() -> bool,
    ) -> Result<Self, LegacyIssue> {
        Ok(Self {
            source,
            reader: MaintenanceJsonReader::new(
                Window {
                    file,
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
