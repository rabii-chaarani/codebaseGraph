mod append;
mod append_document;
mod buffer;
mod checksums;
mod chunks;
mod codec;
mod counts;
mod documents;
mod final_index;
mod final_run;
mod finish;
mod flush;
mod flush_documents;
mod indexing;
mod merge;
mod metadata;
mod occurrences;
mod order;
mod populate;
mod postings;
mod queue;
mod reader;
mod reduce;
mod size;
mod spilled;
mod stem;
mod stream;
mod targets;
mod terms;
mod tokenize;
mod tokens;
use super::io::*;
use super::model::*;
use super::sidecar_path;
use crate::error::NativeError;
use crate::protocol::SearchBackendMetadata;
use populate::build_inner;
use serde::Deserialize;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

const MAX_TERM_BYTES: usize = 256;
const MAX_MERGE_FAN_IN: usize = 32;
const MERGE_READER_ACCOUNTED_BYTES: usize = 768;
const MERGE_READER_BUFFER_BYTES: usize = 256;

#[derive(Clone, Copy, Debug)]
pub(crate) struct SearchIndexBuildRequest<'a> {
    pub(crate) db_path: &'a Path,
    pub(crate) staging_dir: &'a Path,
    pub(crate) chunk_bytes: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct SearchIndexBuildResult {
    pub(crate) metadata: SearchBackendMetadata,
    pub(crate) spill_bytes: u64,
    pub(crate) high_water_bytes: u64,
}

pub(crate) fn build(
    request: SearchIndexBuildRequest<'_>,
) -> Result<SearchIndexBuildResult, NativeError> {
    if request.chunk_bytes == 0 {
        return Err(NativeError::InvalidInput(
            "search chunk target must be positive".into(),
        ));
    }
    ensure_targets_absent(request.db_path)?;
    let run_root = PathBuf::from(format!(
        "{}.search-runs-{}",
        request.db_path.display(),
        std::process::id()
    ));
    fs::create_dir_all(&run_root)?;

    let result = build_inner(request, &run_root);
    let cleanup = fs::remove_dir_all(&run_root);
    match (result, cleanup) {
        (Ok(result), Ok(())) => Ok(result),
        (Ok(_), Err(error)) => Err(error.into()),
        (Err(error), _) => Err(error),
    }
}

struct Documents {
    documents: BufWriter<File>,
    document_offsets: BufWriter<File>,
    document_lengths: BufWriter<File>,
}
#[derive(Default)]
struct Counts {
    documents: u64,
    tokens: u64,
}
struct StagedNodeChunks {
    staging_dir: PathBuf,
    stem: String,
    index: usize,
    finished: bool,
}

use final_index::write_final_index;
use stream::stream_staged_nodes;
use targets::ensure_targets_absent;
pub(super) use tokenize::tokenize;
#[derive(Default)]
struct PostingState {
    term: Option<String>,
    document: u64,
    frequency: u32,
    documents: u32,
    offset: u64,
    count: u64,
}
struct NodeArraySeed<'a, F> {
    callback: &'a mut F,
    callback_error: &'a mut Option<NativeError>,
}

struct NodeArrayVisitor<'a, F> {
    callback: &'a mut F,
    callback_error: &'a mut Option<NativeError>,
}

#[derive(Debug, Deserialize)]
struct SearchSchema {
    #[serde(default)]
    search_indexes: Vec<SearchIndexSpec>,
}

#[derive(Debug, Deserialize)]
struct SearchIndexSpec {
    #[serde(default)]
    fields: Vec<String>,
    #[serde(default)]
    layer: String,
    #[serde(default)]
    node_types: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Occurrence {
    term: String,
    document_id: u64,
}

struct OccurrenceSorter {
    root: PathBuf,
    chunk_limit: usize,
    buffered: Vec<Occurrence>,
    buffered_term_bytes: usize,
    buffered_bytes: usize,
    runs: Vec<PathBuf>,
    next_run: usize,
    spill_bytes: u64,
    high_water_bytes: usize,
}

struct OccurrenceReader {
    reader: BufReader<File>,
}

#[derive(Eq, PartialEq)]
struct HeapOccurrence {
    occurrence: Occurrence,
    reader_index: usize,
}

use codec::write_occurrence;
use merge::merge_occurrence_runs;

#[cfg(test)]
mod tests;
