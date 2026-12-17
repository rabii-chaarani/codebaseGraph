use super::build::tokenize;
use super::io::*;
use super::model::*;
use super::sidecar_path;
use crate::error::NativeError;
use crate::protocol::SearchBackendMetadata;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::fs::{self, File};
use std::io::{BufReader, Seek, SeekFrom};
use std::path::Path;

const MAX_TERM_BYTES: usize = 256;
const MAX_QUERY_TERMS: usize = 32;
const MAX_METADATA_BYTES: u64 = 64 * 1024;

mod compare;
mod documents;
mod files;
mod manifest;
mod tables;
mod validate;
use manifest::validate_metadata;
pub(crate) use validate::validate;

mod cursor;
mod cursors;
mod group;
mod query;
mod rank;
mod results;
mod score;
mod select;
use rank::{candidate_order, retain_best};
use score::{bm25_term_score, inverse_document_frequency, round6};
mod search;
pub(crate) use search::search;
mod dictionary;
mod entries;
mod fetch;
mod find;
mod lengths;
mod postings;
mod sequence;
use dictionary::validate_lexicon_and_postings;
use find::find_lexicon_entries;
struct PostingCursor {
    file: File,
    remaining: u32,
    idf: f64,
}

#[derive(Eq, PartialEq)]
struct HeapPosting {
    document_id: u64,
    term_frequency: u32,
    cursor_index: usize,
}

#[derive(Clone, Debug)]
struct Candidate {
    document_id: u64,
    index_order: u32,
    score: f64,
}

fn invalid(message: &str) -> NativeError {
    NativeError::InvalidInput(message.to_string())
}

#[cfg(test)]
#[test]
fn table_size_checks_header_overflow() {
    assert!(tables::size(1, u64::MAX, 1, "overflow").is_err());
}

#[cfg(test)]
#[test]
fn lexicon_rejects_repeated_term() {
    let e = crate::search_index::model::LexiconEntry {
        term: "a".into(),
        postings_offset: 0,
        document_frequency: 1,
    };
    assert!(sequence::check(Some(&e.term), 0, &e).is_err());
}

#[cfg(test)]
#[test]
fn query_normalizes_duplicates() {
    assert_eq!(query::terms("A a").unwrap().len(), 1);
}

fn matching_entries(
    database_path: &Path,
    query: &str,
) -> Result<BTreeMap<String, LexiconEntry>, NativeError> {
    let terms = query::terms(query)?;
    if terms.is_empty() {
        return Ok(BTreeMap::new());
    }
    find_lexicon_entries(database_path, &terms)
}
