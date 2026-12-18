use super::super::{decoder::Input, producer::literal::equals};
use super::sha1;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, KeyEncoding, Span, ValidationIssue,
};

pub(in crate::storage::maintenance::inspection::validation) fn partition_id_matches<
    S: ByteSource + ?Sized,
>(
    source: &S,
    path: Span,
    id: Span,
) -> Result<bool, ValidationIssue> {
    let digest = sha1::hash(Input::read(source, path, KeyEncoding::JsonDecoded)?)?;
    let mut expected = [0; 20];
    let hex = b"0123456789abcdef";
    for (pair, byte) in expected
        .as_chunks_mut::<2>()
        .0
        .iter_mut()
        .zip(&digest[..10])
    {
        pair[0] = hex[usize::from(byte >> 4)];
        pair[1] = hex[usize::from(byte & 15)];
    }
    equals(source, id, &expected)
}
