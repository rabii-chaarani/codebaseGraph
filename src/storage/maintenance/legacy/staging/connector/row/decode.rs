use super::super::super::{Span, StagingIssue, StagingProfile};
use super::super::{input::Line, schema::id_literal};

pub(in crate::storage::maintenance::legacy::staging::connector) fn fields(
    line: &Line,
    profile: StagingProfile,
    role: &[u8],
) -> Result<[Span; 3], StagingIssue> {
    let body = line.body()?;
    let from_end = comma(body)?;
    let to_end = from_end + 1 + comma(&body[from_end + 1..])?;
    if !id_literal(&body[..from_end], profile.from)
        || !id_literal(&body[from_end + 1..to_end], profile.to)
        || &body[to_end + 1..] != role
    {
        return Err(StagingIssue::Unknown);
    }
    let span = |start: usize, end: usize| Span {
        start: line.start + start as u64,
        end: line.start + end as u64,
    };
    Ok([
        span(0, from_end),
        span(from_end + 1, to_end),
        span(to_end + 1, body.len()),
    ])
}

fn comma(bytes: &[u8]) -> Result<usize, StagingIssue> {
    bytes
        .iter()
        .position(|byte| *byte == b',')
        .ok_or(StagingIssue::Unknown)
}
