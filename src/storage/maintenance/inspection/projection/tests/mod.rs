use super::*;
use std::fs::File;
use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use {
    crate::storage::locks::FixedControlKind, crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

#[test]
fn numeric_projection_preserves_the_input_cursor() {
    use std::io::{Seek, SeekFrom};
    let fixture = Fixture::new(br#"{"schema_version":3,"ignored":[1,-2,3.5]}"#);
    let mut file = fixture.file();
    file.seek(SeekFrom::Start(2)).unwrap();
    let memory = CleanupMemory::new(32768).unwrap();
    let projection = project_config(&file, &memory).unwrap();
    assert_eq!(
        projection.field(ConfigField::SchemaVersion),
        ScalarProjection::Number { unsigned: Some(3) }
    );
    assert_eq!(file.stream_position().unwrap(), 2);
}

struct Fixture {
    path: PathBuf,
}
impl Fixture {
    fn new(bytes: &[u8]) -> Self {
        let path = std::env::temp_dir().join(format!(
            "cleanup-projection-{}",
            crate::storage::layout::generation::managed_generation_id()
        ));
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .unwrap();
        std::io::Write::write_all(&mut file, bytes).unwrap();
        Self { path }
    }
    fn file(&self) -> File {
        File::open(&self.path).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
fn projected(
    bytes: &[u8],
) -> Result<(Fixture, ConfigProjection, CleanupMemory), ProjectionFailure> {
    let fixture = Fixture::new(bytes);
    let memory = CleanupMemory::new(32768).unwrap();
    let projection = project_config(&fixture.file(), &memory)?;
    Ok((fixture, projection, memory))
}
#[test]
fn dc_projection_matches_current_config_scalars_duplicates_and_escaped_keys() {
    for bytes in [
        br#"{}"#.as_slice(),
        br#"{"schema_version":1,"repo_root":null,"database_path":"raw/../db.ldb"}"#,
        br#"{"schema_version":2,"schema_version":3,"repo_root":"old","repo_root":"new"}"#,
        br#"{"schema_version":2.0,"storage_root":{},"manifest_path":false}"#,
        br#"{"schema_version":-0,"repo_root":["x"],"ignored":{"schema_version":3}}"#,
        br#"{"schema\u005fversion":3,"database\u005fpath":"a\\b\"c"}"#,
    ] {
        let ordinary: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        let (fixture, projection, memory) = projected(bytes).unwrap();
        for (field, key) in [
            (ConfigField::SchemaVersion, "schema_version"),
            (ConfigField::Repository, "repo_root"),
            (ConfigField::Storage, "storage_root"),
            (ConfigField::Database, "database_path"),
            (ConfigField::Manifest, "manifest_path"),
        ] {
            let expected = match ordinary.get(key) {
                None => ScalarProjection::Missing,
                Some(serde_json::Value::Null) => ScalarProjection::Null,
                Some(serde_json::Value::Number(n)) => ScalarProjection::Number {
                    unsigned: n.as_u64(),
                },
                Some(serde_json::Value::String(s)) => {
                    let actual = projection
                        .string(&fixture.file(), field, &memory)
                        .unwrap()
                        .unwrap();
                    assert_eq!(actual.as_slice(), s.as_bytes());
                    assert!(matches!(
                        projection.field(field),
                        ScalarProjection::String(_)
                    ));
                    continue;
                }
                _ => ScalarProjection::Other,
            };
            assert_eq!(projection.field(field), expected, "{key}");
        }
    }
}
#[test]
fn dc_projection_decodes_utf8_surrogates_and_all_json_escapes_exactly() {
    let bytes = br#"{"repo_root":"\uD83D\uDE00/\u00e9/\b\f\n\r\t\/\\\""}"#;
    let ordinary: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    let (fixture, projection, memory) = projected(bytes).unwrap();
    let decoded = projection
        .string(&fixture.file(), ConfigField::Repository, &memory)
        .unwrap()
        .unwrap();
    assert_eq!(
        decoded.as_slice(),
        ordinary["repo_root"].as_str().unwrap().as_bytes()
    );
    assert_eq!(
        std::str::from_utf8(decoded.as_slice())
            .unwrap()
            .chars()
            .next(),
        Some('😀')
    );
}
#[test]
fn dc_projection_streams_large_ignored_keys_values_and_limits_only_decoded_storage() {
    let mut bytes = b"{\"".to_vec();
    bytes.extend(std::iter::repeat_n(b'x', 100_000));
    bytes.extend_from_slice(b"\":\"");
    bytes.extend(std::iter::repeat_n(b'y', 200_000));
    bytes.extend_from_slice(b"\",\"repo_root\":\"");
    bytes.extend(std::iter::repeat_n(b'z', 100_000));
    bytes.extend_from_slice(b"\",\"schema_version\":3}");
    let (fixture, projection, memory) = projected(&bytes).unwrap();
    assert_eq!(
        projection.field(ConfigField::SchemaVersion),
        ScalarProjection::Number { unsigned: Some(3) }
    );
    let before = memory.used();
    assert!(memory.peak() <= memory.limit());
    assert!(matches!(
        projection.string(&fixture.file(), ConfigField::Repository, &memory),
        Err(ProjectionFailure::Resource(ResourceLimit::CeilingExceeded))
    ));
    assert_eq!(memory.used(), before);
    drop(projection);
    assert!(memory.used() < before);
}
#[test]
fn dc_projection_validates_long_ignored_numbers_like_ordinary_loader_without_cutoff() {
    let values = [
        "0".into(),
        "-0".into(),
        "2.0".into(),
        "2e0".into(),
        format!("0.{}", "0".repeat(10_000)),
        format!("1e{}", "0".repeat(10_000)),
        "1e309".into(),
        "-1e99999999999999999999".into(),
        "9".repeat(10_000),
    ];
    for value in values {
        let bytes = format!("{{\"ignored\":[{value}],\"schema_version\":2}}");
        let expected = serde_json::from_str::<serde_json::Value>(&bytes).is_ok();
        assert_eq!(
            projected(bytes.as_bytes()).is_ok(),
            expected,
            "numeric prefix {:?}",
            &value[..value.len().min(20)]
        );
    }
}
#[test]
fn dc_projection_requires_complete_object_and_preserves_loader_depth_errors() {
    for bytes in [
        b"null".as_slice(),
        b"[]",
        b"{} {}",
        br#"{"repo_root":"\ud800"}"#,
        br#"{"x":01}"#,
        br#"{"x":true,}"#,
    ] {
        assert!(projected(bytes).is_err());
    }
    let bytes = format!("{{\"ignored\":{}0{}}}", "[".repeat(140), "]".repeat(140));
    assert!(serde_json::from_str::<serde_json::Value>(&bytes).is_err());
    assert!(projected(bytes.as_bytes()).is_err());
}
#[test]
fn projection_rejects_changed_content_when_the_metadata_stamp_matches() {
    let (fixture, mut projection, memory) =
        projected(br#"{"repo_root":"old","ignored":"one"}"#).unwrap();
    fs::write(&fixture.path, br#"{"repo_root":"old","ignored":"two"}"#).unwrap();
    let mut file = fixture.file();
    use std::io::{Seek, SeekFrom};
    file.seek(SeekFrom::Start(2)).unwrap();
    // Isolate the content check from timestamp resolution and publication.
    projection.source = FixedFileStamp::capture(&file, FixedControlKind::File).unwrap();
    projection.source.recheck(&file).unwrap();
    let before = memory.used();
    assert!(matches!(
        projection.string(&file, ConfigField::Repository, &memory),
        Err(ProjectionFailure::Changed)
    ));
    assert_eq!(memory.used(), before);
    assert_eq!(file.stream_position().unwrap(), 2);
}
#[test]
fn dc_projection_rechecks_current_source_before_decoding_and_does_not_move_file_cursor() {
    let (fixture, projection, memory) =
        projected(br#"{"repo_root":"old","schema_version":3}"#).unwrap();
    let mut file = fixture.file();
    use std::io::{Seek, SeekFrom};
    file.seek(SeekFrom::Start(2)).unwrap();
    let value = projection
        .string(&file, ConfigField::Repository, &memory)
        .unwrap()
        .unwrap();
    assert_eq!(value.as_slice(), b"old");
    assert_eq!(file.stream_position().unwrap(), 2);
    drop(value);
    fs::write(&fixture.path, br#"{"repo_root":"new","schema_version":3}"#).unwrap();
    assert!(matches!(
        projection.string(&file, ConfigField::Repository, &memory),
        Err(ProjectionFailure::Changed)
    ));
}
