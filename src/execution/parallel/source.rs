use super::*;

pub(super) fn parse(
    snapshot: &SourceSnapshot,
    profile: &LanguageProfile,
) -> Result<(parser::ParseOutput, f64), NativeError> {
    let parse_started = Instant::now();
    let mut parse_snapshot = snapshot.clone();
    parse_snapshot.source = Some(read_snapshotted_source(snapshot)?);
    let parse = parser::parse_file(&parse_snapshot, profile)?;
    drop(parse_snapshot);
    let parse_seconds = elapsed_seconds(parse_started);
    Ok((parse, parse_seconds))
}
