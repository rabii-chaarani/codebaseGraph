use super::*;
use {
    crate::storage::maintenance::inspection::validation::compare_native_json,
    crate::storage::maintenance::inspection::validation::BorrowedFileSource,
    crate::storage::maintenance::inspection::validation::Span,
};
#[test]
#[ignore = "requires separately generated actual public-producer187 synthetic fixtures"]
fn dc_native_actual_producer187_selected_strings_and_support_rows() {
    let root = std::path::PathBuf::from(
        std::env::var_os("DC_S3_NATIVE_FIXTURES").expect("explicit synthetic fixture directory"),
    );
    let oracle: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("oracle-results.json")).unwrap()).unwrap();
    let string = |value: &serde_json::Value| -> String {
        let s = value.as_str().unwrap();
        serde_json::from_str(
            s.strip_prefix("String(")
                .unwrap()
                .strip_suffix(')')
                .unwrap(),
        )
        .unwrap()
    };
    for case in oracle["cases"].as_array().unwrap() {
        let name = case["fixture"].as_str().unwrap();
        assert!(name.starts_with("synthetic_native_"));
        let mut expected = std::collections::BTreeMap::new();
        for (index, query) in case["native_oracles"].as_array().unwrap()[..4]
            .iter()
            .enumerate()
        {
            for row in query["rows"].as_array().unwrap() {
                let id = string(&row[0]);
                let fields = match index {
                    0 => [
                        id.clone(),
                        string(&row[1]),
                        "repository".into(),
                        string(&row[2]),
                        string(&row[1]),
                    ],
                    1 => [
                        id.clone(),
                        string(&row[1]),
                        "sourceroot".into(),
                        string(&row[2]),
                        string(&row[2]),
                    ],
                    2 => [
                        id.clone(),
                        "file".into(),
                        string(&row[1]),
                        string(&row[2]),
                        string(&row[1]),
                    ],
                    3 => {
                        let kind = string(&row[1]);
                        let source = string(&row[2]);
                        let target = string(&row[3]);
                        [
                            id.clone(),
                            kind.clone(),
                            source.clone(),
                            target.clone(),
                            format!("Contains|{source}|{target}|{kind}"),
                        ]
                    }
                    _ => unreachable!(),
                };
                assert!(expected.insert(id, fields).is_none());
            }
        }
        let path = root
            .join(name)
            .join(".codebaseGraph")
            .join(format!("{name}_graph.ldb"));
        let mut file = std::fs::File::open(path).unwrap();
        let memory = CleanupMemory::new(1024 * 1024).unwrap();
        let source = BorrowedFileSource::new(&mut file, &memory).unwrap();
        let mut actual = 0;
        scan_native_selected43(&source, &memory, &mut || Ok(()), &mut |row| {
            let mut fields = Vec::new();
            for locator in row.fields[..4].iter() {
                let l = locator.unwrap();
                let s = NativeStringSource::new(&source, l, &memory)?;
                let mut bytes = vec![0; s.len() as usize];
                s.read_at(0, &mut bytes)?;
                fields.push(String::from_utf8(bytes).unwrap());
            }
            let want = expected.remove(&fields[0]).unwrap();
            assert_eq!(&fields[..], &want[..4]);
            let metadata = NativeStringSource::new(&source, row.fields[4].unwrap(), &memory)?;
            assert_eq!(
                compare_native_json(
                    want[4].as_bytes(),
                    Span {
                        start: 0,
                        end: want[4].len() as u64
                    },
                    &metadata,
                    row.canonical_key.unwrap(),
                    &memory
                )?,
                std::cmp::Ordering::Equal
            );
            actual += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(actual, 7);
        assert!(expected.is_empty());
        assert!(memory.peak() < 64 * 1024);
        eprintln!(
            "{name}: exact7selected rows+5fields+canonical metadata; requestedpeak={}",
            memory.peak()
        );
        // A changed incarnation/cancellation invalidates the entire pass,
        // including rows already observed by the provisional callback.
        let mut checks = 0;
        let result = scan_native_selected43(
            &source,
            &memory,
            &mut || {
                checks += 1;
                if checks > 3 {
                    Err(NativeUnknown::Source(ValidationIssue::Io(
                        std::io::ErrorKind::Interrupted,
                    )))
                } else {
                    Ok(())
                }
            },
            &mut |_| Ok(()),
        );
        assert!(result.is_err());
        let epoch = std::cell::Cell::new(0);
        let mut provisional = 0;
        let changed = scan_native_selected43(
            &source,
            &memory,
            &mut || {
                if epoch.get() == 0 {
                    Ok(())
                } else {
                    Err(NativeUnknown::SourceChanged)
                }
            },
            &mut |_| {
                provisional += 1;
                epoch.set(1);
                Ok(())
            },
        );
        assert_eq!(changed, Err(NativeUnknown::SourceChanged));
        assert_eq!(provisional, 1);
    }
}
