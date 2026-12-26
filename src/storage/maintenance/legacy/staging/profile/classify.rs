use super::connector::connector_profile;
use super::filename::PayloadName;
use super::names::table_index;
use super::{StagingPayloadKind, StagingProfile};

/// Exact flat producer filenames/chunking. Unknown names remain protected.
pub(crate) fn staging_profile(name: &[u8]) -> Option<StagingProfile> {
    let name = PayloadName::parse(name)?;
    if name.csv {
        return connector_profile(name.stem, name.chunk);
    }
    let table = table_index(name.stem)?;
    Some(StagingProfile {
        kind: if table < 37 {
            StagingPayloadKind::Node
        } else {
            StagingPayloadKind::Edge
        },
        table,
        from: 0,
        to: 0,
        chunk: name.chunk,
    })
}
