use super::Witnesses;
use crate::storage::maintenance::legacy::association::{
    validation, ByteSource, CleanupMemory, KeyEncoding, Span, ValidationIssue, WitnessKey,
};
use std::cmp::Ordering;

mod raw;

struct Key<'a> {
    source: &'a dyn ByteSource,
    span: Span,
    encoding: KeyEncoding,
}

impl Witnesses<'_> {
    pub(super) fn compare_keys(
        &self,
        left: WitnessKey,
        right: WitnessKey,
        memory: &CleanupMemory,
    ) -> Result<Ordering, ValidationIssue> {
        // Initialize the compressed stream before the native DATA scratch
        // occupies the cleanup stack, including in unoptimized embedding apps.
        if matches!(left, WitnessKey::Native { .. })
            && matches!(
                right,
                WitnessKey::Cache {
                    logical_len: Some(_),
                    ..
                }
            )
        {
            return self
                .compare_in_order(right, left, memory)
                .map(Ordering::reverse);
        }
        self.compare_in_order(left, right, memory)
    }

    fn compare_in_order(
        &self,
        left: WitnessKey,
        right: WitnessKey,
        memory: &CleanupMemory,
    ) -> Result<Ordering, ValidationIssue> {
        self.with_key(left, memory, |source, span, encoding| {
            let left = Key {
                source,
                span,
                encoding,
            };
            self.with_key(right, memory, |source, span, encoding| {
                compare(
                    &left,
                    &Key {
                        source,
                        span,
                        encoding,
                    },
                    memory,
                )
            })
        })
    }
}

fn compare(
    left: &Key<'_>,
    right: &Key<'_>,
    memory: &CleanupMemory,
) -> Result<Ordering, ValidationIssue> {
    let (a, ap) = (left.source, left.span);
    let (b, bp) = (right.source, right.span);
    match (left.encoding, right.encoding) {
        (KeyEncoding::JsonDecoded, KeyEncoding::JsonDecoded) => {
            validation::compare_decoded_spans(a, ap, b, bp, memory)
        }
        (KeyEncoding::NativeUtf8, KeyEncoding::JsonDecoded) => {
            validation::compare_native_json(a, ap, b, bp, memory)
        }
        (KeyEncoding::JsonDecoded, KeyEncoding::NativeUtf8) => {
            validation::compare_native_json(b, bp, a, ap, memory).map(Ordering::reverse)
        }
        _ => raw::compare(left, right, memory),
    }
}
