use super::records::{ConnectorRecord, EndpointSide};
use crate::error::NativeError;
use crate::staging_writer::files::{
    copy_path, finish_output, stage_file_stem, write_csv_field, StagingOutputFile,
};
use crate::staging_writer::spill::{encode_output, encode_record, SpillMetrics};
use serde::Serialize;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

pub(super) struct JsonTableSink {
    staging_dir: PathBuf,
    chunk_limit: usize,
    metrics: SpillMetrics,
    current_table: Option<String>,
    chunk_index: usize,
    writer: Option<BufWriter<StagingOutputFile>>,
    first_row: bool,
    current_bytes: usize,
    copy_statements: Vec<String>,
    row_count: usize,
}

impl JsonTableSink {
    pub(super) fn new(staging_dir: &Path, chunk_limit: usize, metrics: SpillMetrics) -> Self {
        Self {
            staging_dir: staging_dir.to_path_buf(),
            chunk_limit,
            metrics,
            current_table: None,
            chunk_index: 0,
            writer: None,
            first_row: true,
            current_bytes: 0,
            copy_statements: Vec::new(),
            row_count: 0,
        }
    }

    pub(super) fn push<T: Serialize>(&mut self, table: &str, row: &T) -> Result<(), NativeError> {
        let encoded = encode_record(row)?;
        let _charge = self.metrics.charge(encoded.capacity());
        if self.current_table.as_deref() != Some(table) {
            self.close_chunk()?;
            self.current_table = Some(table.to_string());
            self.chunk_index = 0;
            self.open_chunk()?;
        }
        let separator_bytes = usize::from(!self.first_row);
        let projected_bytes = self
            .current_bytes
            .checked_add(separator_bytes)
            .and_then(|bytes| bytes.checked_add(encoded.len()))
            .and_then(|bytes| bytes.checked_add(2))
            .ok_or_else(|| NativeError::InvalidInput("staging JSON size overflow".into()))?;
        if !self.first_row && projected_bytes > self.chunk_limit {
            self.close_chunk()?;
            self.chunk_index = self.chunk_index.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("staging JSON chunk index overflow".to_string())
            })?;
            self.open_chunk()?;
        }
        let writer = self.writer.as_mut().ok_or_else(|| {
            NativeError::InvalidInput("staging JSON writer is not open".to_string())
        })?;
        if !self.first_row {
            writer.write_all(b",")?;
            self.current_bytes = self.current_bytes.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("staging JSON byte count overflow".to_string())
            })?;
        }
        writer.write_all(&encoded)?;
        self.current_bytes = self
            .current_bytes
            .checked_add(encoded.len())
            .ok_or_else(|| {
                NativeError::InvalidInput("staging JSON byte count overflow".to_string())
            })?;
        self.first_row = false;
        self.row_count = self
            .row_count
            .checked_add(1)
            .ok_or_else(|| NativeError::InvalidInput("staging row count overflow".to_string()))?;
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<(Vec<String>, usize), NativeError> {
        self.close_chunk()?;
        Ok((self.copy_statements, self.row_count))
    }

    fn open_chunk(&mut self) -> Result<(), NativeError> {
        let table = self.current_table.as_deref().ok_or_else(|| {
            NativeError::InvalidInput("staging JSON table is not selected".to_string())
        })?;
        let path = chunked_output_path(
            &self.staging_dir,
            &stage_file_stem(table),
            "json",
            self.chunk_index,
        );
        let mut writer = BufWriter::new(StagingOutputFile::create(&path)?);
        writer.write_all(b"[")?;
        self.copy_statements
            .push(format!("COPY `{}` FROM \"{}\";", table, copy_path(&path)));
        self.writer = Some(writer);
        self.first_row = true;
        self.current_bytes = 1;
        Ok(())
    }

    fn close_chunk(&mut self) -> Result<(), NativeError> {
        if let Some(mut writer) = self.writer.take() {
            writer.write_all(b"]\n")?;
            finish_output(writer)?;
        }
        self.current_bytes = 0;
        Ok(())
    }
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

impl ConnectorSink {
    pub(super) fn new(staging_dir: &Path, chunk_limit: usize, metrics: SpillMetrics) -> Self {
        Self {
            staging_dir: staging_dir.to_path_buf(),
            chunk_limit,
            metrics,
            current_group: None,
            chunk_index: 0,
            writer: None,
            current_bytes: 0,
            rows_in_chunk: 0,
            copy_statements: Vec::new(),
            row_count: 0,
        }
    }

    pub(super) fn push(&mut self, connector: &ConnectorRecord) -> Result<(), NativeError> {
        let group = (
            connector.relation.clone(),
            connector.side,
            connector.from_type.clone(),
            connector.to_type.clone(),
        );
        if self.current_group.as_ref() != Some(&group) {
            self.close_chunk()?;
            self.current_group = Some(group);
            self.chunk_index = 0;
            self.open_chunk()?;
        }
        let encoded = encode_output(|writer| {
            write_csv_field(writer, &connector.from_id)?;
            writer.write_all(b",")?;
            write_csv_field(writer, &connector.to_id)?;
            writer.write_all(b",")?;
            write_csv_field(writer, &connector.role)?;
            writer.write_all(b"\r\n")
        })?;
        let _charge = self.metrics.charge(encoded.capacity());
        let projected_bytes = self
            .current_bytes
            .checked_add(encoded.len())
            .ok_or_else(|| NativeError::InvalidInput("staging connector size overflow".into()))?;
        if self.rows_in_chunk > 0 && projected_bytes > self.chunk_limit {
            self.close_chunk()?;
            self.chunk_index = self.chunk_index.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("staging connector chunk index overflow".to_string())
            })?;
            self.open_chunk()?;
        }
        let writer = self.writer.as_mut().ok_or_else(|| {
            NativeError::InvalidInput("staging connector writer is not open".to_string())
        })?;
        writer.write_all(&encoded)?;
        self.current_bytes = self
            .current_bytes
            .checked_add(encoded.len())
            .ok_or_else(|| {
                NativeError::InvalidInput("staging connector byte count overflow".to_string())
            })?;
        self.rows_in_chunk = self.rows_in_chunk.checked_add(1).ok_or_else(|| {
            NativeError::InvalidInput("staging connector chunk row count overflow".to_string())
        })?;
        self.row_count = self.row_count.checked_add(1).ok_or_else(|| {
            NativeError::InvalidInput("staging connector row count overflow".to_string())
        })?;
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<(Vec<String>, usize), NativeError> {
        self.close_chunk()?;
        Ok((self.copy_statements, self.row_count))
    }

    fn open_chunk(&mut self) -> Result<(), NativeError> {
        let (relation, side, from_type, to_type) =
            self.current_group.as_ref().ok_or_else(|| {
                NativeError::InvalidInput("staging connector group is not selected".to_string())
            })?;
        let connector_table = match side {
            EndpointSide::Source => format!("FROM_{relation}"),
            EndpointSide::Target => format!("TO_{relation}"),
        };
        let stem = format!(
            "{}__{}__{}",
            stage_file_stem(&connector_table),
            stage_file_stem(from_type),
            stage_file_stem(to_type)
        );
        let path = chunked_output_path(&self.staging_dir, &stem, "csv", self.chunk_index);
        let mut writer = BufWriter::new(StagingOutputFile::create(&path)?);
        writer.write_all(CONNECTOR_HEADER)?;
        self.copy_statements.push(format!(
            "COPY `{}` FROM \"{}\" (header=true, from=\"{}\", to=\"{}\");",
            connector_table,
            copy_path(&path),
            from_type,
            to_type
        ));
        self.writer = Some(writer);
        self.current_bytes = CONNECTOR_HEADER.len();
        self.rows_in_chunk = 0;
        Ok(())
    }

    fn close_chunk(&mut self) -> Result<(), NativeError> {
        if let Some(writer) = self.writer.take() {
            finish_output(writer)?;
        }
        self.current_bytes = 0;
        self.rows_in_chunk = 0;
        Ok(())
    }
}

pub(super) const CONNECTOR_HEADER: &[u8] = b"from_id,to_id,role\r\n";

fn chunked_output_path(root: &Path, stem: &str, extension: &str, index: usize) -> PathBuf {
    if index == 0 {
        root.join(format!("{stem}.{extension}"))
    } else {
        root.join(format!("{stem}__{index:06}.{extension}"))
    }
}
