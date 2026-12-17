use super::*;
pub(super) fn external_or_rejected(href: &str) -> Option<LinkResolution> {
    if href.is_empty() {
        return Some(LinkResolution::Rejected {
            message: "link target is empty".to_string(),
        });
    }

    if href.starts_with("//") {
        return Some(LinkResolution::External);
    }

    if let Some(scheme) = link_scheme(href) {
        return Some(if is_safe_external_scheme(scheme) {
            LinkResolution::External
        } else {
            LinkResolution::Rejected {
                message: format!("link `{href}` uses rejected scheme `{scheme}`"),
            }
        });
    }
    None
}
