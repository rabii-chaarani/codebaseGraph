use super::*;
use ResolutionStatus::*;
const LIB: &str = "def validate():\n    pass\n";
const USE: &str = "from auth import validate as check\ncheck()";
fn lookup(name: &str, code: &str, mut extra: Vec<SyntaxInput>) -> Resolution {
    extra.push(python("app.py", code));
    let mut result = None;
    fixture(name, extra, |s| {
        result = Some(resolve_symbol(s, at(code.rfind('(').unwrap() - 1)).unwrap())
    });
    result.unwrap()
}

#[test]
fn follows_only_the_imported_name() {
    for (n, (code, path)) in [
        (USE, "auth.py"),
        ("from auth import validate\nvalidate()", "auth/__init__.py"),
    ]
    .iter()
    .enumerate()
    {
        let r = lookup(
            &format!("alias-{n}"),
            code,
            vec![python(path, LIB), python("other.py", LIB)],
        );
        assert_eq!(r.status, Resolved);
        assert_eq!(r.files_examined, 2);
        assert_eq!(r.evidence, Some("explicit_import"));
        let hit = r.definition.unwrap();
        assert_eq!(hit.id.path, *path);
        assert_eq!(hit.preview.as_deref(), Some("validate"));
    }
}

#[test]
fn never_follows_an_unproven_import() {
    for (n, (code, files, status, count)) in [
        (USE, vec![], Unresolved, 1),
        (
            USE,
            vec![python("auth.py", LIB), python("auth/__init__.py", LIB)],
            Ambiguous,
            1,
        ),
        (
            USE,
            vec![python("auth.py", "from app import check as validate")],
            Unsupported,
            2,
        ),
        (
            USE,
            vec![python("auth.py", "validate=1\nvalidate=2")],
            Ambiguous,
            2,
        ),
        (
            USE,
            vec![python("auth.py", "if enabled:\n    validate=1")],
            Unsupported,
            2,
        ),
        (
            "from app import validate\nvalidate()",
            vec![],
            Unsupported,
            1,
        ),
        (
            "from auth import *\nvalidate()",
            vec![python("auth.py", LIB)],
            Unsupported,
            1,
        ),
        (
            "from .auth import validate\nvalidate()",
            vec![python("auth.py", LIB)],
            Unsupported,
            1,
        ),
        (
            "from auth import validate\nvalidate=1\nvalidate()",
            vec![python("auth.py", LIB)],
            Ambiguous,
            1,
        ),
        (
            "from auth import validate as check\nvalidate()",
            vec![python("auth.py", LIB)],
            Unresolved,
            1,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let r = lookup(&format!("imports-{n}"), code, files);
        assert_eq!(r.status, status, "case {n}");
        assert_eq!(r.files_examined, count);
        assert!(!r.complete && r.definition.is_none());
    }
}

#[test]
fn parameter_shadows_import_without_opening_module() {
    let code = "from auth import validate\ndef run(validate):\n    validate()";
    let r = lookup("shadow-import", code, vec![python("auth.py", LIB)]);
    assert_eq!(r.evidence, Some("parameter"));
    assert_eq!(r.files_examined, 1);
}

#[test]
fn do_not_confirm_conditional_imports() {
    let r = lookup(
        "conditional",
        "if enabled:\n    from auth import validate\nvalidate()",
        vec![python("auth.py", LIB)],
    );
    assert_eq!(r.status, Unsupported);
    assert_eq!(r.files_examined, 1);
}
