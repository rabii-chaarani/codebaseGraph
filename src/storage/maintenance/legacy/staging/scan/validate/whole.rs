mod finish;
mod open;
mod rows;

use super::super::super::{Source, TokenKind};
use super::super::Scanner;
use super::{CleanupMemory, StagingIssue, StagingPayloadCertificate, StagingRowWitness};

pub(super) fn json(
    source: &Source<'_>,
    row: StagingRowWitness,
    source_context: [u8; 32],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    emit: &mut dyn FnMut(&StagingRowWitness) -> Result<(), StagingIssue>,
) -> Result<StagingPayloadCertificate, StagingIssue> {
    let mut scan = open::whole_json(source, memory, cancel)?;
    let (rows, witness_chain) = rows::complete(&mut scan, row, emit)?;
    finish::certificate(scan, row, source_context, rows, witness_chain)
}
