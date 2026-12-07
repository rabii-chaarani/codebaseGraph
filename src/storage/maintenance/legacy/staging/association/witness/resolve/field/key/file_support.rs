use super::super::super::super::super::super::validation;
use super::super::super::super::super::identity::support_id;
use super::{CleanupMemory, KeyEncoding, Projection, Source, StagingRowWitness, ValidationIssue};

pub(super) fn id(
    source: &Source<'_>,
    row: &StagingRowWitness,
    root: &[u8],
    memory: &CleanupMemory,
) -> Result<Projection, ValidationIssue> {
    let mut file_id = [0; 64];
    let count = validation::copy_decoded_key(
        source,
        row.fields[0],
        KeyEncoding::JsonDecoded,
        &mut file_id,
        memory,
    )?;
    let (value, len) = support_id(root, &file_id[..count], b"source_root_file", memory)?;
    Ok(Projection::Support(value, len))
}
