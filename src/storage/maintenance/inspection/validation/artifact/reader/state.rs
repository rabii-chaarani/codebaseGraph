use crate::storage::maintenance::inspection::validation::{
    ArtifactFacts, CleanupMemory, JoinEvent, JsonToken, MaintenanceJsonReader, MemoryReservation,
    ValidationIssue,
};

use super::source;

pub(in crate::storage::maintenance::inspection::validation::artifact) struct Scanner<'a, S: ?Sized>
{
    pub(in crate::storage::maintenance::inspection::validation::artifact) source: &'a S,
    pub(in crate::storage::maintenance::inspection::validation::artifact) memory: &'a CleanupMemory,
    pub(in crate::storage::maintenance::inspection::validation::artifact) reader:
        MaintenanceJsonReader<source::SourceReader<'a, S>>,
    pub(in crate::storage::maintenance::inspection::validation::artifact) peeked: Option<JsonToken>,
    pub(in crate::storage::maintenance::inspection::validation::artifact) facts: ArtifactFacts,
    pub(in crate::storage::maintenance::inspection::validation::artifact) emit:
        &'a mut dyn FnMut(JoinEvent) -> Result<(), ValidationIssue>,
    pub(in crate::storage::maintenance::inspection::validation::artifact) _floor: MemoryReservation,
}
