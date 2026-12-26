use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};
use crate::storage::maintenance::legacy::association::{LegacyIssue, ManifestRecord, Scanner};

mod fields;
mod record;

#[derive(Clone, Copy)]
enum Mode {
    Manifest,
    Cache,
}

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::association) fn manifest_entry(
        &mut self,
    ) -> Result<ManifestRecord, LegacyIssue> {
        let token = self.token()?;
        scan(self, token, Mode::Manifest)
    }

    pub(in crate::storage::maintenance::legacy::association) fn cache_entry(
        &mut self,
        token: JsonToken,
    ) -> Result<ManifestRecord, LegacyIssue> {
        scan(self, token, Mode::Cache)
    }
}

fn scan(
    scanner: &mut Scanner<'_>,
    token: JsonToken,
    mode: Mode,
) -> Result<ManifestRecord, LegacyIssue> {
    if token.kind != TokenKind::ObjectStart {
        return Err(LegacyIssue::Unknown);
    }
    let mut entry = record::Entry::default();
    loop {
        let key = scanner.token()?;
        if key.kind == TokenKind::ObjectEnd {
            return record::finish(entry, mode);
        }
        fields::read(scanner, &mut entry, mode, key)?;
    }
}
