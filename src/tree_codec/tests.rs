mod corruption;
mod roundtrip;

use crate::{
    api::{parse_named_tree, TreeCodec},
    protocol::LanguageProfile,
};
use sha2::{Digest, Sha256};

fn profile(language: &str) -> LanguageProfile {
    LanguageProfile {
        language: language.into(),
        grammar_package: String::new(),
        grammar_version: String::new(),
        suffixes: vec![],
        root_node_types: vec![],
        capture_mappings: vec![],
    }
}

fn check(language: &str, source: &str) {
    let config = profile(language);
    let codec = TreeCodec::new(&config, [3; 32]).unwrap();
    let frame = codec.build(source).unwrap();
    let hash = Sha256::digest(source).into();
    assert_eq!(frame.key, codec.key(hash));
    assert_eq!(frame.checksum[..], Sha256::digest(&frame.bytes)[..]);
    let tree = codec.decode(&frame.bytes, hash, frame.checksum).unwrap();
    assert_eq!(tree.tree, parse_named_tree(source, &config).unwrap());
    let mut starts = vec![0];
    starts.extend(source.match_indices('\n').map(|(i, _)| i + 1));
    assert_eq!(tree.line_starts, starts);
    assert_eq!(tree.source_len, source.len());
}

#[test]
fn parallel_builds_are_identical() {
    let p = profile("rust");
    let codec = TreeCodec::new(&p, [0; 32]).unwrap();
    let source = "fn name() { let n = 123; }\n".repeat(2000);
    let expected = codec.build(&source).unwrap();
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| codec.build(&source).unwrap()))
            .collect();
        for job in jobs {
            assert_eq!(expected.bytes, job.join().unwrap().bytes);
        }
    });
}
