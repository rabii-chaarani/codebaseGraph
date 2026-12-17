pub fn statement(json_path: &std::path::Path) -> String {
    format!(
        "COPY Documents FROM '{}'",
        json_path
            .to_string_lossy()
            .replace('\\', "/")
            .replace('\'', "''")
    )
}
#[test]
fn quotes_windows_path() {
    assert_eq!(
        statement(std::path::Path::new(r"C:\data's\a.json")),
        "COPY Documents FROM 'C:/data''s/a.json'"
    );
}
