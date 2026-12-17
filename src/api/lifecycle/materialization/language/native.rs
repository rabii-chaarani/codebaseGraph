pub(super) fn language(extension: Option<&str>) -> Option<&'static str> {
    match extension {
        Some("c") | Some("h") => Some("c"),
        Some("cc") | Some("cpp") | Some("cxx") | Some("hpp") | Some("hh") => Some("cpp"),
        Some("f") | Some("f90") | Some("f95") | Some("for") => Some("fortran"),
        Some("wat") => Some("webassembly"),
        _ => None,
    }
}
