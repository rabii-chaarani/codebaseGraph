use crate::storage::maintenance::collection::json::TokenKind;
use sha2::{Digest, Sha256};
pub fn check_span(kind: TokenKind, span: &[u8]) {
    match kind {
        TokenKind::String {
            decoded_len,
            decoded_sha256,
            ..
        } => {
            let value: String = serde_json::from_slice(span).unwrap();
            assert_eq!(decoded_len, value.len() as u64);
            assert_eq!(
                decoded_sha256,
                <[u8; 32]>::from(Sha256::digest(value.as_bytes()))
            );
        }
        TokenKind::ObjectStart => assert_eq!(span, b"{"),
        TokenKind::ObjectEnd => assert_eq!(span, b"}"),
        TokenKind::ArrayStart => assert_eq!(span, b"["),
        TokenKind::ArrayEnd => assert_eq!(span, b"]"),
        TokenKind::Bool(true) => assert_eq!(span, b"true"),
        TokenKind::Bool(false) => assert_eq!(span, b"false"),
        TokenKind::Null => assert_eq!(span, b"null"),
        TokenKind::Number => {
            serde_json::from_slice::<serde_json::Value>(span).unwrap();
        }
    }
}
