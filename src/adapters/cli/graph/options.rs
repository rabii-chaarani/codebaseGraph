#[derive(Debug)]
pub(crate) struct MetadataOutputOptions {
    pub(crate) format: String,
    pub(crate) pretty: bool,
    pub(crate) help: bool,
}

mod metadata;
mod output;
#[cfg(test)]
#[test]
fn syntax_format_override_is_ordered() {
    let mut output = MetadataOutputOptions::block();
    let args = vec!["--json".into(), "--format".into(), "block".into()];
    assert_eq!(output.consume(&args, 0).unwrap(), Some(1));
    assert_eq!(output.consume(&args, 1).unwrap(), Some(2));
    assert_eq!(output.format, "block");
}
