use super::*;

impl Documents {
    pub(super) fn create(request: SearchIndexBuildRequest<'_>) -> Result<Self, NativeError> {
        let mut documents = BufWriter::new(File::create(sidecar_path(
            request.db_path,
            DOCUMENTS_SUFFIX,
        ))?);
        let mut document_offsets = BufWriter::new(File::create(sidecar_path(
            request.db_path,
            DOCUMENT_OFFSETS_SUFFIX,
        ))?);
        let mut document_lengths = BufWriter::new(File::create(sidecar_path(
            request.db_path,
            DOCUMENT_LENGTHS_SUFFIX,
        ))?);
        write_magic(&mut documents, DOCUMENTS_MAGIC)?;
        write_magic(&mut document_offsets, DOCUMENT_OFFSETS_MAGIC)?;
        write_magic(&mut document_lengths, DOCUMENT_LENGTHS_MAGIC)?;

        Ok(Self {
            documents,
            document_offsets,
            document_lengths,
        })
    }
}
