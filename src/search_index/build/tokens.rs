use super::*;

pub(super) fn collect(
    node: &StagedNode,
    fields: &[String],
    occurrences: &mut OccurrenceSorter,
    document_id: u64,
) -> Result<u32, NativeError> {
    let mut document_length = 0_u32;
    for field in fields {
        tokenize(node.field(field), |term| {
            occurrences.push(Occurrence { term, document_id })?;
            document_length = document_length.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("search document token count overflow".to_string())
            })?;
            Ok(())
        })?;
    }
    Ok(document_length)
}
