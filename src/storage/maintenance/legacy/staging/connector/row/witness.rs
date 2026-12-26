use super::super::super::{extend_chain, Span, StagingRowWitness, STAGING_ROW_BYTES};

pub(in crate::storage::maintenance::legacy::staging::connector) fn record(
    mut row: StagingRowWitness,
    ordinal: u64,
    fields: [Span; 3],
    chain: &mut [u8; 32],
) -> StagingRowWitness {
    row.ordinal = ordinal;
    row.fields[..3].copy_from_slice(&fields);
    let mut bytes = [0; STAGING_ROW_BYTES];
    row.encode(&mut bytes);
    extend_chain(chain, &bytes);
    row
}
