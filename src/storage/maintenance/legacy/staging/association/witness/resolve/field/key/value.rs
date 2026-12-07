use super::super::super::known::resolved;
use super::super::ByteSource;
use super::{KeyEncoding, Projection, Source, Span, ValidationIssue};

impl Projection {
    pub(in crate::storage::maintenance::legacy::staging::association::witness::resolve::field) fn resolve<
        T,
    >(
        &self,
        source: &Source<'_>,
        run: &mut impl FnMut(&dyn ByteSource, Span, KeyEncoding) -> Result<T, ValidationIssue>,
    ) -> Result<T, ValidationIssue> {
        match self {
            Self::Field(span, encoding) => run(source, *span, *encoding),
            Self::Support(bytes, len) => resolved(&bytes[..*len], run),
        }
    }
}
