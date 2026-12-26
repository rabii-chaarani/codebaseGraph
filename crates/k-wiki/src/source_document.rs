//! Shared parsing and error formatting for OKF source documents.

mod errors;
pub(crate) use errors::{io_error_category, yaml_error_message};
#[cfg(test)]
mod tests;

pub(crate) struct SplitFrontmatter<'a> {
    pub(crate) frontmatter: Option<&'a str>,
    pub(crate) frontmatter_start_line: usize,
    pub(crate) body: &'a str,
    pub(crate) body_start_line: usize,
    pub(crate) missing_closing_delimiter: bool,
}

/// Recognize the same exact delimiter lines for bundle reading and authoring.
pub(crate) fn split_frontmatter(content: &str) -> SplitFrontmatter<'_> {
    let mut lines = content.split_inclusive('\n');
    let opening = lines.next().unwrap_or_default();
    if !delimiter(opening) {
        return SplitFrontmatter {
            frontmatter: None,
            frontmatter_start_line: 1,
            body: content,
            body_start_line: 1,
            missing_closing_delimiter: false,
        };
    }
    split_body(&content[opening.len()..])
}

fn delimiter(line: &str) -> bool {
    line.trim_end_matches('\n').trim_end_matches('\r') == "---"
}

fn split_body(content: &str) -> SplitFrontmatter<'_> {
    let mut cursor = 0;
    let mut body_start_line = 2;
    for line in content.split_inclusive('\n') {
        body_start_line += 1;
        if delimiter(line) {
            return SplitFrontmatter {
                frontmatter: Some(&content[..cursor]),
                frontmatter_start_line: 2,
                body: &content[cursor + line.len()..],
                body_start_line,
                missing_closing_delimiter: false,
            };
        }
        cursor += line.len();
    }
    SplitFrontmatter {
        frontmatter: Some(content),
        frontmatter_start_line: 2,
        body: "",
        body_start_line,
        missing_closing_delimiter: true,
    }
}
