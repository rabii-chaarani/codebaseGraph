use super::*;
pub(crate) fn validate(
    database_path: &Path,
    metadata: &SearchBackendMetadata,
) -> Result<(), NativeError> {
    validate_metadata(database_path, metadata, true)?;
    let mut offsets = File::open(sidecar_path(database_path, DOCUMENT_OFFSETS_SUFFIX))?;
    let mut lengths = File::open(sidecar_path(database_path, DOCUMENT_LENGTHS_SUFFIX))?;
    let mut documents = File::open(sidecar_path(database_path, DOCUMENTS_SUFFIX))?;
    read_magic(&mut offsets, DOCUMENT_OFFSETS_MAGIC)?;
    read_magic(&mut lengths, DOCUMENT_LENGTHS_MAGIC)?;
    read_magic(&mut documents, DOCUMENTS_MAGIC)?;

    tables::validate(&offsets, &lengths, metadata)?;
    documents::validate(metadata, &mut offsets, &mut lengths, &mut documents)?;
    validate_lexicon_and_postings(database_path, metadata)
}
