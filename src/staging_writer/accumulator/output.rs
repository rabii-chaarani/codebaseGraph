use super::records::{ConnectorRecord, EndpointSide};
use crate::error::NativeError;
use crate::staging_writer::files::{
    copy_path, finish_output, stage_file_stem, write_csv_field, StagingOutputFile,
};
use crate::staging_writer::spill::{encode_output, encode_record, SpillMetrics};
use serde::Serialize;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

type SinkResult = Result<(Vec<String>, usize), NativeError>;

pub(super) struct JsonTableSink {
    staging_dir: PathBuf,
    chunk_limit: usize,
    metrics: SpillMetrics,
    inputs: crate::staging_writer::result::JsonInputs,
    current_table: Option<String>,
    chunk_index: usize,
    writer: Option<BufWriter<StagingOutputFile>>,
    first_row: bool,
    current_bytes: usize,
    copy_statements: Vec<String>,
    row_count: usize,
}

pub(super) struct ConnectorSink {
    staging_dir: PathBuf,
    chunk_limit: usize,
    metrics: SpillMetrics,
    current_group: Option<(String, EndpointSide, String, String)>,
    chunk_index: usize,
    writer: Option<BufWriter<StagingOutputFile>>,
    current_bytes: usize,
    rows_in_chunk: usize,
    copy_statements: Vec<String>,
    row_count: usize,
}

pub(super) const CONNECTOR_HEADER: &[u8] = b"from_id,to_id,role\r\n";

fn chunked_output_path(root: &Path, stem: &str, extension: &str, index: usize) -> PathBuf {
    if index == 0 {
        root.join(format!("{stem}.{extension}"))
    } else {
        root.join(format!("{stem}__{index:06}.{extension}"))
    }
}

macro_rules! finish_sink {
    () => {
        pub(in crate::staging_writer::accumulator) fn finish(mut self) -> SinkResult {
            self.close_chunk()?;
            Ok((self.copy_statements, self.row_count))
        }
    };
}
mod connector;
mod csv;
mod csv_chunk;
mod csv_rotation;
mod csv_row;
mod json;
mod json_chunk;
mod json_rotation;
mod json_row;
#[cfg(test)]
#[test]
fn csv_encodes_relation_fields_in_order() {
    let record = ConnectorRecord {
        relation: "CALL".into(),
        side: EndpointSide::Source,
        from_type: "A".into(),
        to_type: "B".into(),
        from_id: "x,y".into(),
        to_id: "q".into(),
        role: "r".into(),
    };
    assert_eq!(csv::encode(&record).unwrap(), b"\"x,y\",q,r\r\n");
}

fn write_row(
    writer: &mut Option<BufWriter<StagingOutputFile>>,
    bytes: &mut usize,
    encoded: &[u8],
    format: &str,
) -> Result<(), NativeError> {
    let writer = writer
        .as_mut()
        .ok_or_else(|| NativeError::InvalidInput(format!("staging {format} writer is not open")))?;
    writer.write_all(encoded)?;
    *bytes = bytes.checked_add(encoded.len()).ok_or_else(|| {
        NativeError::InvalidInput(format!("staging {format} byte count overflow"))
    })?;
    Ok(())
}
