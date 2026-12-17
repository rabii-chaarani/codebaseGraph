use super::*;
pub(super) fn render_diagnostics_table(diagnostics: &[RenderedDiagnostic]) -> String {
    if diagnostics.is_empty() {
        return "<section class=\"panel\"><h2>Diagnostics</h2><p>No diagnostics published.</p></section>".to_owned();
    }

    let rows = diagnostics
        .iter()
        .map(|diagnostic| {
            let line = diagnostic
                .line
                .map(|line| line.to_string())
                .unwrap_or_else(|| "n/a".to_owned());
            format!(
                "<tr id=\"{anchor}\"><th scope=\"row\">{severity}</th><td><code>{code}</code></td><td><code>{source}</code></td><td>{line}</td><td>{message}</td></tr>",
                anchor = escape_html(&diagnostic.anchor),
                severity = escape_html(&format!("{:?}", diagnostic.severity).to_lowercase()),
                code = escape_html(&diagnostic.code),
                source = escape_html(&diagnostic.source_path),
                line = escape_html(&line),
                message = escape_html(&diagnostic.message),
            )
        })
        .collect::<Vec<_>>()
        .join("");

    format!(
        "<section aria-labelledby=\"diagnostic-table\"><h2 id=\"diagnostic-table\">Diagnostics</h2><div class=\"table-wrap\"><table><thead><tr><th scope=\"col\">Severity</th><th scope=\"col\">Code</th><th scope=\"col\">Source</th><th scope=\"col\">Line</th><th scope=\"col\">Message</th></tr></thead><tbody>{rows}</tbody></table></div></section>"
    )
}
