#[path = "support/semantic/mod.rs"]
mod support;
use codebase_graph::api::*;
use support::{fixture, python};

fn at(byte: usize) -> SemanticTarget<'static> {
    SemanticTarget::Byte {
        path: "app.py",
        byte,
    }
}

#[test]
fn nearest_binding_and_stale_identity() {
    let code = "x = 1\ndef f(x):\n    return x\ndef g():\n    return x\n";
    fixture("nearest", vec![python("app.py", code)], |s| {
        let offset = code.find("return x").unwrap() + 7;
        let r = resolve_symbol(s, at(offset)).unwrap();
        assert!(r.complete);
        assert_eq!(r.status, ResolutionStatus::Resolved);
        assert_eq!(
            r.definition.as_ref().unwrap().bytes.start,
            code.find("(x").unwrap() + 1
        );
        assert_eq!(r.evidence, Some("parameter"));
        assert_eq!(r.files_examined, 1);
        let mut id = syntax_enclosing(s, "app.py", offset).unwrap().unwrap().id;
        assert_eq!(resolve_symbol(s, SemanticTarget::Node(&id)).unwrap(), r);
        id.tree_key.push('0');
        assert!(resolve_symbol(s, SemanticTarget::Node(&id)).is_err());
        assert!(resolve_symbol(s, at(code.len() + 1)).is_err());
        let other = resolve_symbol(s, at(code.rfind('x').unwrap())).unwrap();
        assert_eq!(other.definition.unwrap().bytes.start, 0);
    });
}

#[test]
fn named_call_and_later_local() {
    let code = "def f():\n    pass\nf()\ndef g():\n    f()\n    f = 2\n";
    fixture("calls", vec![python("app.py", code)], |s| {
        let call = resolve_symbol(s, at(code.find("\nf()").unwrap() + 1)).unwrap();
        assert_eq!(call.definition.unwrap().bytes.start, 4);
        let local = resolve_symbol(s, at(code.rfind("f()").unwrap())).unwrap();
        assert_eq!(
            local.definition.unwrap().bytes.start,
            code.rfind("f =").unwrap()
        );
    });
}

#[test]
fn uncertainty_never_invents_a_definition() {
    use ResolutionStatus::*;
    let long = "x".repeat(161);
    let cases = [
        ("x=1\nx=2\nx", Ambiguous),
        ("x", Unresolved),
        (
            "x=0\ndef f():\n    def g(a=(x := 1)):\n        pass\n    return x",
            Unsupported,
        ),
        (
            "x=0\ndef f():\n    def g():\n        x = 1\n    return x",
            Resolved,
        ),
        ("x=1\nobj.x", Unsupported),
        ("x=1\ndef f():\n    global x\n    return x", Unsupported),
        ("x=1\ndef f():\n    x,y = pair\n    return x", Unsupported),
        (
            "x=1\ndef f():\n    for x in items: pass\n    return x",
            Unsupported,
        ),
        ("K=1\nK=2\nK", Unsupported),
        ("x=1\nif :\n    x", Unsupported),
        ("x=1\ndef f(x):\n    return x", Resolved),
        ("x=1\ndef f(x):\n    return x\nx", Resolved),
        ("x=1\ndef f():\n    return obj.x", Unsupported),
        ("x=1\ndef f():\n    return [x for x in x", Unsupported),
        (&format!("{long}=1\n{long}"), Unsupported),
    ];
    for (i, (code, status)) in cases.iter().enumerate() {
        fixture(&format!("risk-{i}"), vec![python("app.py", code)], |s| {
            let r = resolve_symbol(s, at(code.len() - 1)).unwrap();
            assert_eq!(r.status, *status, "{code}");
            assert_eq!(r.complete, *status == Resolved);
            assert_eq!(r.definition.is_some(), r.complete);
        });
    }
}

#[test]
fn annotations_do_not_resolve_against_body_parameters() {
    let code = "x=1\ndef f(x) -> x: pass";
    fixture("annotation", vec![python("app.py", code)], |s| {
        let r = resolve_symbol(s, at(code.find("x: pass").unwrap())).unwrap();
        assert_eq!(r.status, ResolutionStatus::Unsupported);
        assert!(r.definition.is_none());
    });
}

#[path = "support/semantic/imports.rs"]
mod imports;
