use crate::storage::maintenance::inspection::validation::{
    ArtifactFacts, ByteSource, CleanupMemory, JoinEvent, MaintenanceJsonReader, ValidationIssue,
};

use super::reader::{source::SourceReader, Scanner};

mod fields;
mod finish;

pub(crate) fn scan_artifact<S: ByteSource + ?Sized>(
    source: &S,
    memory: &CleanupMemory,
    emit: &mut dyn FnMut(JoinEvent) -> Result<(), ValidationIssue>,
) -> Result<ArtifactFacts, ValidationIssue> {
    let floor = memory.reserve(8192)?;
    let reader = MaintenanceJsonReader::new(SourceReader { source, offset: 0 }, memory)?;
    let mut scanner = Scanner {
        source,
        memory,
        reader,
        peeked: None,
        facts: ArtifactFacts::default(),
        emit,
        _floor: floor,
    };
    scanner.object(fields::NAMES, 15, fields::read)?;
    finish::require(scanner)
}
