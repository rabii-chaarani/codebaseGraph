use super::super::super::{validation, CleanupMemory, Span, ValidationIssue};
use super::super::identity::Slice;
use super::{keys::StagingKey, ReplayStagingCertificates, StagingWitnesses};
use crate::storage::maintenance::inspection::validation::KeyEncoding;

impl<R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'_, R> {
    pub(in crate::storage::maintenance::legacy::staging::association::witness) fn equals(
        &self,
        key: StagingKey,
        literal: &[u8],
        memory: &CleanupMemory,
    ) -> Result<bool, ValidationIssue> {
        self.resolve(key, memory, &mut |source, span, encoding| {
            Ok(validation::compare_encoded_keys(
                source,
                span,
                encoding,
                &Slice(literal),
                Span {
                    start: 0,
                    end: literal.len() as u64,
                },
                KeyEncoding::NativeUtf8,
                memory,
            )? == std::cmp::Ordering::Equal)
        })
    }
    pub(in crate::storage::maintenance::legacy::staging::association::witness) fn key_hash(
        &self,
        key: StagingKey,
        domain: u64,
        memory: &CleanupMemory,
    ) -> Result<[u8; 32], ValidationIssue> {
        self.resolve(key, memory, &mut |source, span, encoding| {
            validation::key_stream_hash(source, span, encoding, domain, memory)
        })
    }
    pub(in crate::storage::maintenance::legacy::staging::association::witness) fn key_compare(
        &self,
        left: StagingKey,
        right: StagingKey,
        memory: &CleanupMemory,
    ) -> Result<std::cmp::Ordering, ValidationIssue> {
        self.resolve(left, memory, &mut |a, sa, ea| {
            self.resolve(right, memory, &mut |b, sb, eb| {
                validation::compare_encoded_keys(a, sa, ea, b, sb, eb, memory)
            })
        })
    }
}
