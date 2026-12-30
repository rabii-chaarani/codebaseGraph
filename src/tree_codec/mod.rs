mod budget;
mod decode;
mod dictionary;
mod encode;
mod frame;
pub(crate) use frame::COMPRESSED;
mod identity;
mod reader;
mod records;
mod symbols;
#[cfg(test)]
mod tests;
mod topology;

use crate::{
    error::NativeError,
    parser::tree_sitter::named::{parse_named_tree, MissingToken, NamedNode, NamedTree},
    protocol::LanguageProfile,
};
use sha2::{Digest, Sha256};
type Result<T> = std::result::Result<T, NativeError>;
const FORMAT: &[u8] = b"CBGT\x01";
fn invalid() -> NativeError {
    NativeError::InvalidInput("invalid or oversized syntax tree artifact".into())
}
fn require(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(invalid())
    }
}

/// One immutable Zstandard frame and its generation inventory entries.
#[derive(Debug)]
pub struct TreeArtifact {
    pub bytes: Vec<u8>,
    pub key: [u8; 32],
    pub checksum: [u8; 32],
}

/// An offline tree with the byte offset of each line, including line one.
#[derive(Debug)]
pub struct DecodedTree {
    pub source_len: usize,
    pub line_starts: Vec<usize>,
    pub tree: NamedTree,
}

/// Resolves one grammar for building and opening syntax artifacts.
pub struct TreeCodec<'a> {
    profile: &'a LanguageProfile,
    selector: &'static str,
    fingerprint: [u8; 32],
    symbols: symbols::Symbols,
}

impl TreeCodec<'_> {
    /// Parse once and return a frame ready for immutable storage.
    pub fn build(&self, source: &str) -> Result<TreeArtifact> {
        let key = self.key(Sha256::digest(source).into());
        let tree = parse_named_tree(source, self.profile)?;
        let raw = encode::payload(source, &tree, key)?;
        let bytes = frame::compress(&raw)?;
        Ok(TreeArtifact {
            key,
            checksum: Sha256::digest(&bytes).into(),
            bytes,
        })
    }
    /// Supply trusted source and physical frame SHA-256 hashes from the generation.
    pub fn decode(
        &self,
        bytes: &[u8],
        source_hash: [u8; 32],
        checksum: [u8; 32],
    ) -> Result<DecodedTree> {
        let raw = frame::expand(bytes, checksum)?;
        decode::payload(&raw, self.key(source_hash), &self.symbols)
    }
}
