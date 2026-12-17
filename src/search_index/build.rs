use super::io::{
    read_magic, sha256_file, write_document, write_document_stat, write_lexicon_entry, write_magic,
    write_u32, write_u64,
};
use super::model::{
    DocumentStat, LexiconEntry, SearchDocument, SearchLayer, SidecarFileMetadata, StagedNode,
    BACKEND_NAME, DOCUMENTS_MAGIC, DOCUMENTS_SUFFIX, DOCUMENT_LENGTHS_MAGIC,
    DOCUMENT_LENGTHS_SUFFIX, DOCUMENT_OFFSETS_MAGIC, DOCUMENT_OFFSETS_SUFFIX, FORMAT_VERSION,
    LEXICON_MAGIC, LEXICON_SUFFIX, METADATA_SUFFIX, OCCURRENCES_MAGIC, POSTINGS_MAGIC,
    POSTINGS_SUFFIX, SIDECAR_SUFFIXES,
};
use super::sidecar_path;
use crate::error::NativeError;
use crate::protocol::SearchBackendMetadata;
use serde::de::{DeserializeSeed, Error as DeError, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fmt;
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

mod append_document;
mod documents;
mod indexing;
mod metadata;
mod tokens;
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
fn build_inner(
    request: SearchIndexBuildRequest<'_>,
    run_root: &Path,
) -> Result<SearchIndexBuildResult, NativeError> {
    let schema: SearchSchema =
        serde_json::from_str(include_str!("../../assets/graph_schema.json"))?;
    let mut occurrences = OccurrenceSorter::new(run_root, request.chunk_bytes)?;

    let mut docs = Documents::create(request)?;
    let (documents, tokens) = indexing::populate(schema, request, &mut occurrences, &mut docs)?;
    docs.finish()?;
    metadata::finish(request, documents, tokens, &mut occurrences)
}
struct StagedNodeChunks {
    staging_dir: PathBuf,
    stem: String,
    index: usize,
    finished: bool,
}

impl StagedNodeChunks {
    fn new(staging_dir: &Path, node_type: &str) -> Self {
        Self {
            staging_dir: staging_dir.to_path_buf(),
            stem: stage_file_stem(node_type),
            index: 0,
            finished: false,
        }
    }
}

impl Iterator for StagedNodeChunks {
    type Item = PathBuf;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        let path = if self.index == 0 {
            self.staging_dir.join(format!("{}.json", self.stem))
        } else {
            self.staging_dir
                .join(format!("{}__{:06}.json", self.stem, self.index))
        };
        if !path.is_file() {
            self.finished = true;
            return None;
        }
        self.index = match self.index.checked_add(1) {
            Some(index) => index,
            None => {
                self.finished = true;
                return None;
            }
        };
        Some(path)
    }
}

fn ensure_targets_absent(database_path: &Path) -> Result<(), NativeError> {
    for suffix in SIDECAR_SUFFIXES {
        let path = sidecar_path(database_path, suffix);
        if path.exists() {
            return Err(NativeError::InvalidInput(format!(
                "search sidecar target already exists: {}",
                path.display()
            )));
        }
    }
    Ok(())
}

mod final_index;
mod occurrences;
mod postings;
use final_index::write_final_index;
#[derive(Default)]
struct PostingState {
    term: Option<String>,
    document: u64,
    frequency: u32,
    documents: u32,
    offset: u64,
    count: u64,
}
pub(super) fn tokenize(
    text: &str,
    mut emit: impl FnMut(String) -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    let mut term = String::new();
    for character in text.chars() {
        if character.is_alphanumeric() || character == '_' {
            for lowercase in character.to_lowercase() {
                if term.len().saturating_add(lowercase.len_utf8()) <= MAX_TERM_BYTES {
                    term.push(lowercase);
                }
            }
        } else if !term.is_empty() {
            emit(std::mem::take(&mut term))?;
        }
    }
    if !term.is_empty() {
        emit(term)?;
    }
    Ok(())
}

fn stage_file_stem(name: &str) -> String {
    let stem = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_string();
    if stem.is_empty() {
        "table".to_string()
    } else {
        stem
    }
}

fn stream_staged_nodes(
    path: &Path,
    mut callback: impl FnMut(StagedNode) -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    let file = File::open(path)?;
    let mut deserializer = serde_json::Deserializer::from_reader(BufReader::new(file));
    let mut callback_error = None;
    let seed = NodeArraySeed {
        callback: &mut callback,
        callback_error: &mut callback_error,
    };
    let decode_result = seed.deserialize(&mut deserializer);
    if let Some(error) = callback_error {
        return Err(error);
    }
    decode_result.map_err(NativeError::Json)
}

struct NodeArraySeed<'a, F> {
    callback: &'a mut F,
    callback_error: &'a mut Option<NativeError>,
}

impl<'de, F> DeserializeSeed<'de> for NodeArraySeed<'_, F>
where
    F: FnMut(StagedNode) -> Result<(), NativeError>,
{
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_seq(NodeArrayVisitor {
            callback: self.callback,
            callback_error: self.callback_error,
        })
    }
}

struct NodeArrayVisitor<'a, F> {
    callback: &'a mut F,
    callback_error: &'a mut Option<NativeError>,
}

impl<'de, F> Visitor<'de> for NodeArrayVisitor<'_, F>
where
    F: FnMut(StagedNode) -> Result<(), NativeError>,
{
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON array of staged graph nodes")
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        while let Some(node) = sequence.next_element::<StagedNode>()? {
            if let Err(error) = (self.callback)(node) {
                *self.callback_error = Some(error);
                return Err(A::Error::custom("staged node callback failed"));
            }
        }
        Ok(())
    }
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

mod append;
mod buffer;
mod final_run;
mod finish;
mod flush;
mod reduce;
mod spilled;
struct OccurrenceReader {
    reader: BufReader<File>,
}

#[derive(Eq, PartialEq)]
struct HeapOccurrence {
    occurrence: Occurrence,
    reader_index: usize,
}

mod codec;
mod merge;
mod order;
mod queue;
mod reader;
use codec::write_occurrence;
use merge::merge_occurrence_runs;
#[cfg(test)]
#[test]
fn occurrence_term_rejects_invalid_utf8_and_oversized_terms() {
    assert!(codec::term(&mut &[0xff_u8][..], 1).is_err());
    assert!(codec::term(&mut &[][..], MAX_TERM_BYTES + 1).is_err());
}
#[cfg(test)]
#[test]
fn merge_width_is_bounded_at_both_ends() {
    assert_eq!(finish::fan_in(0), 2);
    assert_eq!(finish::fan_in(usize::MAX), MAX_MERGE_FAN_IN);
}
#[cfg(test)]
#[test]
fn posting_counts_repeated_terms_per_document() {
    let mut state = PostingState::default();
    let (mut l, mut p) = (Vec::new(), Vec::new());
    for id in [1, 1, 2] {
        state
            .accept(
                Occurrence {
                    term: "alpha".into(),
                    document_id: id,
                },
                &mut l,
                &mut p,
            )
            .unwrap();
    }
    assert_eq!(state.documents, 1);
    assert_eq!(state.frequency, 1);
    assert_eq!(&p[8..], &2_u32.to_le_bytes());
}

mod size;
mod terms;

mod counts;

#[cfg(test)]
#[test]
fn document_counts_detect_token_overflow() {
    let mut counts = Counts {
        documents: 1,
        tokens: u64::MAX,
    };
    assert!(counts.add(1).is_err());
}
mod checksums;
mod flush_documents;
