use crate::storage::maintenance::collection::json::JsonToken;
use crate::storage::maintenance::inspection::validation;
use crate::storage::maintenance::inspection::validation::KeyEncoding;
use crate::storage::maintenance::legacy::association::span;
use crate::storage::maintenance::legacy::association::LegacyIssue;
use crate::storage::maintenance::legacy::association::Scanner;

impl<'a> Scanner<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn key(
        &self,
        t: JsonToken,
    ) -> Result<[u8; 32], LegacyIssue> {
        self.string(t)?;
        let mut bytes = [0; 64];
        if validation::copy_decoded_key(
            self.source,
            span(t),
            KeyEncoding::JsonDecoded,
            &mut bytes,
            self.memory,
        )? != 64
        {
            return Err(LegacyIssue::Unknown);
        }
        let mut key = [0; 32];
        for (i, pair) in bytes.as_chunks::<2>().0.iter().enumerate() {
            let digit = |b| match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                _ => None,
            };
            key[i] = digit(pair[0]).ok_or(LegacyIssue::Unknown)? * 16
                + digit(pair[1]).ok_or(LegacyIssue::Unknown)?;
        }
        Ok(key)
    }
}
