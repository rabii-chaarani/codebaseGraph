use super::*;
pub(super) fn string_slot<'a>(
    fields: &'a mut StandardFrontmatter,
    key: &str,
) -> Option<&'a mut Option<String>> {
    match key {
        "type" => Some(&mut fields.type_name),
        "title" => Some(&mut fields.title),
        "description" => Some(&mut fields.description),
        "resource" => Some(&mut fields.resource),
        "timestamp" => Some(&mut fields.timestamp),
        "okf_version" => Some(&mut fields.okf_version),
        _ => None,
    }
}
