const fn names_for(kind: &'static str) -> [&'static str; 8] {
    [
        "id",
        kind,
        "label",
        "kind",
        "path",
        "source_id",
        "target_id",
        "metadata",
    ]
}
const NODE: [&str; 8] = names_for("table");
const EDGE: [&str; 8] = names_for("edge_type");

pub(super) fn names(edge: bool) -> &'static [&'static str] {
    if edge {
        &EDGE
    } else {
        &NODE
    }
}
