use super::files::{create_staging_directory, finish_output, StagingOutputFile};
use crate::error::NativeError;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering as AtomicOrdering};
use std::sync::Arc;

const MAX_MERGE_FAN_IN: usize = 32;
const LENGTH_PREFIX_BYTES: usize = std::mem::size_of::<u32>();

pub(super) trait SpillRecord: Serialize + DeserializeOwned {
    type Key: Clone + Ord;

    fn sort_key(&self) -> Self::Key;
    fn key_bytes(key: &Self::Key) -> usize;
}

#[derive(Clone, Debug, Default)]
pub(super) struct SpillMetrics {
    inner: Arc<SpillMetricsInner>,
}

#[derive(Debug, Default)]
struct SpillMetricsInner {
    bytes_written: AtomicU64,
    current_bytes: AtomicUsize,
    high_water_bytes: AtomicUsize,
}

pub(super) struct LiveMemoryCharge {
    metrics: SpillMetrics,
    bytes: usize,
}

mod accounting;
mod live;
struct BufferedRecord<K> {
    key: K,
    encoded: Vec<u8>,
}

#[derive(Clone, Debug)]
struct RunDescriptor {
    path: PathBuf,
}

pub(super) struct SortedSpool<T: SpillRecord> {
    root: PathBuf,
    prefix: String,
    chunk_limit: usize,
    buffered: Vec<BufferedRecord<T::Key>>,
    buffered_bytes: usize,
    runs: Vec<RunDescriptor>,
    next_run: usize,
    metrics: SpillMetrics,
    marker: PhantomData<T>,
}

mod buffer;
mod flush;
mod insert;
mod runs;
mod spool;
pub(super) struct SortedStream<T: SpillRecord> {
    readers: Vec<Option<RunReader>>,
    heap: BinaryHeap<HeapItem<T>>,
    heap_bytes: usize,
    outstanding_bytes: usize,
    pending_reader: Option<usize>,
    metrics: SpillMetrics,
    cleanup: Option<inputs::Inputs>,
}

pub(super) struct RecordFileWriter<T: Serialize> {
    writer: BufWriter<StagingOutputFile>,
    metrics: SpillMetrics,
    marker: PhantomData<T>,
}

pub(super) struct RecordFileReader<T: DeserializeOwned> {
    reader: RunReader,
    marker: PhantomData<T>,
}

mod cleanup;
mod heap;
mod inputs;
mod merge;
mod ordering;
mod start;
mod stream;
use merge::{heap_item_bytes, merge_run_group};
struct HeapItem<T: SpillRecord> {
    key: T::Key,
    reader_index: usize,
    encoded: Vec<u8>,
    record: T,
    accounted_bytes: usize,
}

struct RunReader {
    reader: BufReader<File>,
}

#[derive(Default)]
struct FallibleBuffer {
    bytes: Vec<u8>,
}

mod allocation;
mod codec;
mod decode;
mod reader;
mod records;
use codec::write_encoded;
pub(super) use codec::{encode_output, encode_record};
#[cfg(test)]
mod tests;

#[cfg(test)]
mod retirement_tests;
