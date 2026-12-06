use super::{LegacyIssue, ManifestRecord, Mode};
use crate::storage::maintenance::inspection::validation::Span;

#[derive(Default)]
pub(super) struct Entry {
    pub(super) seen: u16,
    pub(super) strings: [Span; 4],
    pub(super) key: [u8; 32],
    pub(super) counts: [u64; 2],
}

pub(super) fn finish(entry: Entry, mode: Mode) -> Result<ManifestRecord, LegacyIssue> {
    let required = match mode {
        Mode::Manifest => 31,
        Mode::Cache => 127,
    };
    if entry.seen & required != required {
        return Err(LegacyIssue::Unknown);
    }
    let [path, hash, language, partition] = entry.strings;
    let [nodes, edges] = entry.counts;
    Ok(ManifestRecord {
        path,
        hash,
        language,
        partition,
        key: entry.key,
        nodes,
        edges,
    })
}
