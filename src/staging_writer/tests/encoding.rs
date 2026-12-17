use super::*;

#[test]
fn copy_path_normalizes_windows_separators_for_ladybug() {
    let path = Path::new(r#"C:\Users\runner\AppData\Local\Temp\thing "one".json"#);

    assert_eq!(
        super::super::files::copy_path(path),
        r#"C:/Users/runner/AppData/Local/Temp/thing \"one\".json"#
    );
}

#[test]
fn copy_path_strips_windows_extended_prefix_for_ladybug() {
    let path = Path::new(r#"\\?\C:\Users\runner\AppData\Local\Temp\thing.json"#);

    assert_eq!(
        super::super::files::copy_path(path),
        "C:/Users/runner/AppData/Local/Temp/thing.json"
    );
}

#[test]
fn csv_field_streaming_escapes_quotes_without_building_a_second_string() {
    let mut output = Vec::new();

    super::super::files::write_csv_field(&mut output, "naïve,\"value\"\n").unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "\"naïve,\"\"value\"\"\n\""
    );
}
