//! Shared parsing and error formatting for OKF source documents.

use std::io;

pub(crate) struct SplitFrontmatter<'a> {
    pub(crate) frontmatter: Option<&'a str>,
    pub(crate) frontmatter_start_line: usize,
    pub(crate) body: &'a str,
    pub(crate) body_start_line: usize,
    pub(crate) missing_closing_delimiter: bool,
}

/// Recognize the same exact delimiter lines for bundle reading and authoring.
pub(crate) fn split_frontmatter(content: &str) -> SplitFrontmatter<'_> {
    let first_line_end = content
        .find('\n')
        .map(|index| index + 1)
        .unwrap_or(content.len());
    if content[..first_line_end]
        .trim_end_matches('\n')
        .trim_end_matches('\r')
        != "---"
    {
        return SplitFrontmatter {
            frontmatter: None,
            frontmatter_start_line: 1,
            body: content,
            body_start_line: 1,
            missing_closing_delimiter: false,
        };
    }

    let mut cursor = first_line_end;
    let mut line_number = 2;
    while cursor < content.len() {
        let next_break = content[cursor..]
            .find('\n')
            .map(|offset| cursor + offset + 1)
            .unwrap_or(content.len());
        let line = content[cursor..next_break]
            .trim_end_matches('\n')
            .trim_end_matches('\r');
        if line == "---" {
            return SplitFrontmatter {
                frontmatter: Some(&content[first_line_end..cursor]),
                frontmatter_start_line: 2,
                body: &content[next_break..],
                body_start_line: line_number + 1,
                missing_closing_delimiter: false,
            };
        }
        cursor = next_break;
        line_number += 1;
    }

    SplitFrontmatter {
        frontmatter: Some(&content[first_line_end..]),
        frontmatter_start_line: 2,
        body: "",
        body_start_line: line_number,
        missing_closing_delimiter: true,
    }
}

/// Derive public context from typed errors, never their dependency display text.
pub(crate) fn io_error_category(error: &io::Error) -> &'static str {
    match error.kind() {
        io::ErrorKind::NotFound => "not found",
        io::ErrorKind::PermissionDenied => "permission denied",
        io::ErrorKind::AlreadyExists => "already exists",
        io::ErrorKind::InvalidInput => "invalid input",
        io::ErrorKind::InvalidData => "invalid data",
        io::ErrorKind::Interrupted => "interrupted",
        io::ErrorKind::TimedOut => "timed out",
        io::ErrorKind::UnexpectedEof => "unexpected end of file",
        io::ErrorKind::WriteZero => "unable to write data",
        io::ErrorKind::WouldBlock => "temporarily unavailable",
        _ => "I/O error",
    }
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
