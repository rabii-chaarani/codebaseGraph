use super::*;
type Origins = BTreeMap<(String, String), usize>;
pub(super) fn origins(loaded: &[LoadedBundle]) -> Origins {
    loaded
        .iter()
        .flat_map(|bundle| {
            bundle.entries.iter().map(|entry| {
                (
                    (bundle.id.clone(), entry.source_path.clone()),
                    entry.document.body_start_line.saturating_sub(1),
                )
            })
        })
        .collect::<BTreeMap<_, _>>()
}
pub(super) fn adjust_lines(bundle: &mut crate::model::Bundle, origins: &Origins) {
    // Only compiler locations are body-relative. Reader and conformance
    // diagnostics already refer to complete source documents.
    for diagnostic in &mut bundle.diagnostics {
        if let (Some(line), Some(offset)) = (
            &mut diagnostic.line,
            origins.get(&(bundle.id.clone(), diagnostic.source_path.clone())),
        ) {
            *line = line.saturating_add(*offset);
        }
    }
}
