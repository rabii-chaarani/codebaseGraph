use super::names::{stem_equal, table_index, EDGES};
use super::{StagingPayloadKind, StagingProfile};

pub(super) fn connector_profile(stem: &[u8], chunk: u64) -> Option<StagingProfile> {
    let (rest, side) = endpoint_side(stem)?;
    let (relation, endpoints) = split_pair(rest)?;
    let edge = EDGES.iter().position(|name| stem_equal(relation, name))?;
    let (from, to) = split_pair(endpoints)?;
    Some(StagingProfile {
        kind: StagingPayloadKind::Connector,
        table: (62 + side * EDGES.len() + edge) as u8,
        from: table_index(from)?,
        to: table_index(to)?,
        chunk,
    })
}

fn endpoint_side(stem: &[u8]) -> Option<(&[u8], usize)> {
    stem.strip_prefix(b"from_")
        .map(|rest| (rest, 0))
        .or_else(|| stem.strip_prefix(b"to_").map(|rest| (rest, 1)))
}

fn split_pair(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let at = bytes.windows(2).position(|pair| pair == b"__")?;
    Some((&bytes[..at], &bytes[at + 2..]))
}
