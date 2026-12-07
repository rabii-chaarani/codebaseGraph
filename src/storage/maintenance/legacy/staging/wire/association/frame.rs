use super::super::super::{ReplaySummary, StagingIssue};
use super::super::identity::{get_id, put_id};
use super::super::number::{get64, put64};
use super::super::seal::{checked, finish};
use super::StagingAssociation;

impl StagingAssociation {
    pub(crate) fn encode(&self, out: &mut [u8; 512]) {
        out.fill(0);
        out[..8].copy_from_slice(b"CGSTGA01");
        put_id(&mut out[16..32], self.root);
        put_id(&mut out[32..48], self.repository);
        out[48..80].copy_from_slice(&self.source_context);
        out[80..112].copy_from_slice(&self.summary.digest);
        put64(&mut out[112..], self.summary.payloads);
        put64(&mut out[120..], self.summary.rows);
        put64(&mut out[128..], 1);
        finish(out);
    }
    /// Decodes retained facts only. The caller must authenticate the exact
    /// completed private cohort/source context before using them for admission.
    pub(crate) fn decode(bytes: &[u8; 512]) -> Result<Self, StagingIssue> {
        if &bytes[..8] != b"CGSTGA01"
            || !checked(bytes)
            || get64(&bytes[128..]) != 1
            || !reserved_clear(bytes)
            || get64(&bytes[112..]) == 0
            || get64(&bytes[120..]) == 0
        {
            return Err(StagingIssue::Unknown);
        }
        Ok(Self {
            root: get_id(&bytes[16..32]),
            repository: get_id(&bytes[32..48]),
            source_context: bytes[48..80].try_into().unwrap(),
            summary: ReplaySummary {
                payloads: get64(&bytes[112..]),
                rows: get64(&bytes[120..]),
                digest: bytes[80..112].try_into().unwrap(),
            },
        })
    }
}

fn reserved_clear(bytes: &[u8; 512]) -> bool {
    bytes[8..16]
        .iter()
        .chain(&bytes[136..480])
        .all(|byte| *byte == 0)
}
