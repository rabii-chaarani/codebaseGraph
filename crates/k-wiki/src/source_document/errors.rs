use std::io;
/// Derive public context from typed errors, never their dependency display text.
pub(crate) fn io_error_category(error: &io::Error) -> &'static str {
    const CATEGORIES: &[(io::ErrorKind, &str)] = &[
        (io::ErrorKind::NotFound, "not found"),
        (io::ErrorKind::PermissionDenied, "permission denied"),
        (io::ErrorKind::AlreadyExists, "already exists"),
        (io::ErrorKind::InvalidInput, "invalid input"),
        (io::ErrorKind::InvalidData, "invalid data"),
        (io::ErrorKind::Interrupted, "interrupted"),
        (io::ErrorKind::TimedOut, "timed out"),
        (io::ErrorKind::UnexpectedEof, "unexpected end of file"),
        (io::ErrorKind::WriteZero, "unable to write data"),
        (io::ErrorKind::WouldBlock, "temporarily unavailable"),
    ];
    CATEGORIES
        .iter()
        .find_map(|(kind, description)| (*kind == error.kind()).then_some(*description))
        .unwrap_or("I/O error")
}

pub(crate) fn yaml_error_message(
    error: &yaml_serde::Error,
    category: &str,
    start_line: usize,
) -> String {
    match error.location() {
        Some(location) => format!(
            "{category} at line {}, column {}",
            start_line + location.line().saturating_sub(1),
            location.column()
        ),
        None => format!("{category} at line {start_line}"),
    }
}
