use super::*;
#[test]
fn dc_legacy_fixed_certificate_rejects_reserved_and_torn_frames() {
    let root = std::env::temp_dir().join(format!(
        "legacy-codec-{}",
        crate::storage::layout::generation::managed_generation_id()
    ));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("payload");
    std::fs::write(&path, b"\"key\"").unwrap();
    let stamp =
        FixedFileStamp::capture(&File::open(&path).unwrap(), FixedControlKind::File).unwrap();
    let fields = [Span { start: 0, end: 5 }; 5];
    let facts = [
        LegacyProjectedFact {
            domain: 1,
            ordinal: 0,
            fields,
        },
        LegacyProjectedFact {
            domain: 2,
            ordinal: 1,
            fields,
        },
        LegacyProjectedFact {
            domain: 3,
            ordinal: 2,
            fields,
        },
        LegacyProjectedFact {
            domain: 4,
            ordinal: 3,
            fields,
        },
        LegacyProjectedFact {
            domain: 4,
            ordinal: 4,
            fields,
        },
    ];
    let certificate = LegacyCacheCertificate {
        key: [1; 32],
        stamp,
        digest: [2; 32],
        facts,
        rows: 5,
        loader_usable: true,
    };
    let mut bytes = [0; LEGACY_CERTIFICATE_BYTES];
    certificate.encode(&mut bytes);
    assert!(LegacyCacheCertificate::decode(&bytes).is_ok());
    for cut in 0..bytes.len() {
        let mut torn = bytes;
        torn[cut..].fill(0);
        if torn != bytes {
            assert!(LegacyCacheCertificate::decode(&torn).is_err(), "cut {cut}")
        }
    }
    let mut reserved = bytes;
    reserved[700] = 1;
    checksum(&mut reserved);
    assert!(LegacyCacheCertificate::decode(&reserved).is_err());
    let mut domain = bytes;
    put_u64(&mut domain[160..], 9);
    checksum(&mut domain);
    assert!(LegacyCacheCertificate::decode(&domain).is_err());
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn dc_legacy_streaming_native_schema_matches_historical_catalog() {
    // Table set projected from the last pre-retirement catalog (7ec50e9).
    let historical = "APIEndpoint Assignment CallExpression Class ClassAttribute
Component Constant ControlFlowBlock Decorator Dependency
DocumentationChunk DocumentationSource ExceptionFlow ExportDeclaration Expression
File Function ImportDeclaration InstanceAttribute Literal
Method Module Parameter Property Query
Reference Repository ReturnType Route Scope
SecretRef SourceRoot Symbol SyntaxCapture TypeAlias
TypeAnnotation Variable"
        .split_ascii_whitespace()
        .collect::<Vec<_>>();
    assert_eq!(historical, TABLE_NAMES[..37]);
    assert_eq!(ENDPOINTS.len(), 396);
}
