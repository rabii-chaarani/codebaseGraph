mod finish;
mod scan;

use super::super::{
    CleanupMemory, Source, StagingIssue, StagingPayloadCertificate, StagingRowWitness,
};
use super::{input::Csv, schema};

pub(in crate::storage::maintenance::legacy::staging) fn validate_connector(
    source: &Source<'_>,
    template: StagingRowWitness,
    source_context: [u8; 32],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    emit: &mut dyn FnMut(&StagingRowWitness) -> Result<(), StagingIssue>,
) -> Result<StagingPayloadCertificate, StagingIssue> {
    let _floor = scan::reserve(memory)?;
    let role = schema::role(template.profile)?;
    schema::validate_relation(template.profile)?;
    let mut csv = Csv::new(source, 0, cancel);
    csv.header()?;
    let (rows, witness_chain) = scan::complete(&mut csv, template, role, emit)?;
    finish::certificate(
        source,
        template,
        source_context,
        csv,
        rows,
        witness_chain,
        cancel,
    )
}
