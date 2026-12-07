use super::DecodedString;
use crate::storage::maintenance::collection::json::TokenKind;
use sha2::Digest;

impl DecodedString {
    pub(in crate::storage::maintenance::collection::json::string) fn into_token(
        self,
        key: bool,
    ) -> TokenKind {
        TokenKind::String {
            key,
            decoded_len: self.len,
            decoded_sha256: self.hash.finalize().into(),
            producer_escapes: self.producer_escapes,
        }
    }
}
