use super::super::super::identity::Slice;
use super::{
    ByteSource, KeyEncoding, ReplayStagingCertificates, Span, StagingWitnesses, ValidationIssue,
};

impl<R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'_, R> {
    pub(super) fn known(&self, index: u8) -> Result<&[u8], ValidationIssue> {
        let values: [&[u8]; 9] = [
            self.label,
            self.repository,
            &self.repo_id.0[..self.repo_id.1],
            &self.root_id.0[..self.root_id.1],
            b"repository",
            b"sourceroot",
            b"repository_source_root",
            b"source_root_file",
            &self.contains_id.0[..self.contains_id.1],
        ];
        values
            .get(usize::from(index))
            .copied()
            .ok_or(ValidationIssue::Schema)
    }
}

pub(super) fn resolved<T>(
    bytes: &[u8],
    run: &mut impl FnMut(&dyn ByteSource, Span, KeyEncoding) -> Result<T, ValidationIssue>,
) -> Result<T, ValidationIssue> {
    run(
        &Slice(bytes),
        Span {
            start: 0,
            end: bytes.len() as u64,
        },
        KeyEncoding::NativeUtf8,
    )
}
