use super::*;
pub(super) fn diagnostic_label(status: LinkStatus) -> &'static str {
    match status {
        LinkStatus::Broken => "Broken internal link",
        LinkStatus::Rejected => "Rejected unsafe link",
        LinkStatus::External => "External link",
        LinkStatus::Resolved => "Resolved link",
    }
}

pub(super) fn broken_link_anchor(concept_id: &str, raw_href: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in concept_id.bytes().chain(raw_href.bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("diag-{hash:016x}")
}
