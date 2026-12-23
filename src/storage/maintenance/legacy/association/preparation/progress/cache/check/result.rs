use crate::storage::maintenance::legacy::association::{
    FixedFileStamp, LegacyCacheCertificate, LegacyIssue, LegacyProjectedFact,
};

use crate::storage::maintenance::inspection::validation::ArtifactFacts;

pub(super) fn certificate(
    key: [u8; 32],
    stamp: FixedFileStamp,
    (raw, logical_len): (ArtifactFacts, Option<u64>),
    (digest, facts): ([u8; 32], [LegacyProjectedFact; 5]),
) -> Result<LegacyCacheCertificate, LegacyIssue> {
    let rows = raw
        .actual_nodes
        .checked_add(raw.actual_edges)
        .ok_or(LegacyIssue::Unknown)?;
    let loader_usable = raw.typed_numbers && raw.stable_numbers && raw.metadata_keys_sorted;
    Ok(LegacyCacheCertificate {
        logical_len,
        key,
        stamp,
        digest,
        facts,
        rows,
        loader_usable,
    })
}
