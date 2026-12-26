use super::{raw_equal, schema::NODE_TABLES, ByteSource, LegacyIssue, NativeDefaultFacts};

pub(super) fn check(
    source: &dyn ByteSource,
    index: usize,
    property: usize,
    observed: NativeDefaultFacts,
) -> Result<(), LegacyIssue> {
    let route_role = index >= NODE_TABLES && property == 1;
    match observed {
        NativeDefaultFacts::Null if !route_role => Ok(()),
        NativeDefaultFacts::Text(span) if route_role => {
            let role: &[u8] = if index < 87 { b"source" } else { b"target" };
            if raw_equal(source, span, role)? {
                Ok(())
            } else {
                Err(LegacyIssue::Unknown)
            }
        }
        _ => Err(LegacyIssue::Unknown),
    }
}
