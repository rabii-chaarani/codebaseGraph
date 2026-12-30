use super::*;
use std::path::Path;

const CASES: &[(&str, &str)] = &[
    ("service.py", "python"),
    ("styles.css", "css"),
    ("service.ts", "typescript"),
    ("service.mts", "typescript"),
    ("service.cts", "typescript"),
    ("component.tsx", "tsx"),
    ("service.js", "javascript"),
    ("component.jsx", "javascript"),
    ("module.mjs", "javascript"),
    ("config.cjs", "javascript"),
    ("index.html", "html"),
    ("legacy.htm", "html"),
    ("module.wat", "webassembly"),
    ("MODULE.WAT", "webassembly"),
    ("src/lib.rs", "rust"),
    ("main.go", "go"),
    ("service.c", "c"),
    ("service.h", "c"),
    ("service.cc", "cpp"),
    ("service.cpp", "cpp"),
    ("service.cxx", "cpp"),
    ("service.hpp", "cpp"),
    ("service.hh", "cpp"),
    ("solver.f", "fortran"),
    ("solver.f90", "fortran"),
    ("solver.f95", "fortran"),
    ("solver.for", "fortran"),
];

#[test]
fn base_profiles_recognize_documented_language_suffixes() {
    let profiles = ProfileSet::new(&[]);
    for &(path, language) in CASES {
        assert_eq!(
            profiles.language_for_path(Path::new(path)).as_deref(),
            Some(language),
            "{path} should resolve to {language}"
        );
    }

    for path in ["README.md", "README.mdx"] {
        assert_eq!(profiles.language_for_path(Path::new(path)), None);
    }
    assert_eq!(profiles.language_for_path(Path::new("module.wast")), None);
    assert_eq!(profiles.language_for_path(Path::new("module.wasm")), None);
}
