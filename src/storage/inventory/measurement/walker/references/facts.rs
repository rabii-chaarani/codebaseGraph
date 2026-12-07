//! The scanner recognizes reference keys at their manifest depth. It hashes
//! decoded property names to avoid allocating them and reads only the raw
//! bytes of candidate values. The relative depth distinguishes file entries
//! from unrelated fields that happen to use the same property names.
//!
//! An absent files collection, invalid version, repeated collection, or
//! repeated artifact key in one record makes the witness incomplete. The
//! walker can still measure file sizes when a witness is incomplete.

use std::fs::File;

use sha2::{Digest, Sha256};

use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::collection::json::TokenKind,
};

use super::{values, KeyIndex};

mod containers;
mod keys;

pub(super) struct Facts {
    depth: usize,
    files: bool,
    want_files: bool,
    want_key: bool,
    want_schema: bool,
    schema_valid: bool,
    saw_files: bool,
    valid: bool,
    entry_key_seen: bool,
    files_hash: [u8; 32],
    key_hash: [u8; 32],
    schema_hash: [u8; 32],
}

impl Facts {
    pub(super) fn new() -> Self {
        // Hash property names once. The scanner reports decoded hashes even
        // when a property name was written with JSON escapes.
        Self {
            depth: 0,
            files: false,
            want_files: false,
            want_key: false,
            want_schema: false,
            schema_valid: false,
            saw_files: false,
            valid: true,
            entry_key_seen: false,
            files_hash: Sha256::digest(b"files").into(),
            key_hash: Sha256::digest(b"artifact_key").into(),
            schema_hash: Sha256::digest(b"schema_version").into(),
        }
    }

    pub(super) fn observe(&mut self, token: JsonToken, file: &File, keys: &mut KeyIndex) {
        match token.kind {
            TokenKind::ObjectStart | TokenKind::ArrayStart => self.enter(),
            TokenKind::ObjectEnd | TokenKind::ArrayEnd => self.exit(),
            TokenKind::String {
                key: true,
                decoded_sha256,
                ..
            } => self.key(decoded_sha256),
            TokenKind::Number if self.want_schema => {
                self.schema_valid = values::version(file, token);
                self.want_schema = false;
            }
            _ if self.want_key => {
                self.want_key = false;
                // Record candidates even after observing incomplete evidence.
                // The bounded table still reports exhaustion to the caller.
                self.valid &= values::artifact_key(file, token, keys);
            }
            _ => {}
        }
    }

    pub(super) fn complete(&self) -> bool {
        // An empty files collection is valid. Seeing no files collection
        // supplies no reference witness, even if the version matched.
        self.valid && self.schema_valid && self.saw_files
    }
}
