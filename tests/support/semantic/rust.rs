use super::*;
fn rs(path: &str, source: &str) -> SyntaxInput {
    SyntaxInput {
        path: path.into(),
        source: source.into(),
        fingerprint: syntax_fingerprint("rust").unwrap(),
        profile: codebase_graph::protocol::LanguageProfile {
            language: "rust".into(),
            grammar_package: "tree_sitter_rust".into(),
            grammar_version: "tree_sitter_rust@0.24.2".into(),
            suffixes: vec![],
            root_node_types: vec![],
        },
    }
}
#[test]
fn rust_calls() {
    let src="mod auth; use crate::auth::validate as check; pub fn run(x: i32){let y=x; check(y);} fn hidden(check: fn()){check();}";
    let lib = "pub fn validate(n: i32) {}";
    with_files(
        "rs",
        vec![rs("src/lib.rs", src), rs("src/auth.rs", lib)],
        |root| {
            let read = |s: &str| {
                call(
                    root,
                    "resolve",
                    json!({"path":"src/lib.rs","byte":src.find(s).unwrap()}),
                )
                .unwrap()
            };
            assert_eq!(read("x;")["evidence"], "parameter");
            assert_eq!(read("y)")["evidence"], "local");
            assert_eq!(read("check(y)")["definition"]["id"]["path"], "src/auth.rs");
            let r = call(
                root,
                "calls",
                json!({"path":"src/lib.rs","byte":src.find("run").unwrap()}),
            )
            .unwrap();
            assert_eq!(r["edges"][0]["callee"]["preview"], "validate", "{r}");
            let args =
                json!({"path":"src/auth.rs","byte":lib.find("validate").unwrap(),"scope":"src"});
            let r = call(root, "references", args.clone()).unwrap();
            assert_eq!(r["references"].as_array().unwrap().len(), 1, "{r}");
            let r = call(root, "impact", args).unwrap();
            assert_eq!(r["affected"][0]["definition"]["preview"], "run", "{r}");
            assert_eq!(r["affected"].as_array().unwrap().len(), 1);
        },
    );
}
#[test]
fn let_visibility() {
    let src = "fn f(){} fn go(){f(); let f=f; let f=f; f();}";
    with_files("rs-let", vec![rs("x.rs", src)], |root| {
        let sites: Vec<_> = src.match_indices('f').map(|(i, _)| i).collect();
        for (site, decl) in [(3, 1), (5, 1), (7, 4), (8, 6)] {
            let r = call(root, "resolve", json!({"path":"x.rs","byte":sites[site]})).unwrap();
            assert_eq!(r["definition"]["bytes"]["start"], sites[decl], "{r}");
        }
        let r = call(
            root,
            "calls",
            json!({"path":"x.rs","byte":src.find("go").unwrap()}),
        )
        .unwrap();
        assert_eq!(r["edges"].as_array().unwrap().len(), 1);
        assert_eq!(r["complete"], false);
    });
}
#[test]
fn unproven_imports() {
    for (module, lib, dup) in [
        ("", "pub fn f(){}", false),
        ("mod a;", "fn f(){}", false),
        ("mod a;", "#[cfg(test)] pub fn f(){}", false),
        ("mod a;", "pub fn f(){}", true),
        ("mod a {}", "pub fn f(){}", false),
    ] {
        let src = format!("{module} use crate::a::f; fn run(){{f();}}");
        let mut files = vec![rs("src/main.rs", &src), rs("src/a.rs", lib)];
        if dup {
            files.push(rs("src/a/mod.rs", lib));
        }
        with_files("rs-bad", files, |root| {
            let r = call(
                root,
                "resolve",
                json!({"path":"src/main.rs","byte":src.rfind("f()").unwrap()}),
            )
            .unwrap();
            assert!(r["definition"].is_null(), "{r}");
            if dup {
                assert_eq!(r["status"], "ambiguous");
            }
        });
    }
}

#[test]
fn uncertain_rust_bindings() {
    for src in [
        "fn f(){} fn run(){let r#f=other; f();}",
        "fn f(){} fn run(){let task = |f| f();}",
        "fn f(){} fn run(){let (f, b)=pair; f();}",
        "fn f(){} fn run(){fn inner(f: fn()){f();}}",
    ] {
        with_files("rs-uncertain", vec![rs("x.rs", src)], |root| {
            let r = call(
                root,
                "calls",
                json!({"path":"x.rs","byte":src.find("run").unwrap()}),
            )
            .unwrap();
            assert_eq!(r["edges"], json!([]), "{src}");
        });
    }
}

#[test]
fn deferred_calls_are_unproven() {
    let src = "fn f() {} fn run() { let _later = async { f(); }; }";
    with_files("rust-deferred", vec![rs("x.rs", src)], |root| {
        let outgoing = call(
            root,
            "calls",
            json!({"path":"x.rs","byte":src.find("run").unwrap()}),
        )
        .unwrap();
        let impact = call(root, "impact", json!({"path":"x.rs","byte":0,"scope":"."})).unwrap();
        for r in [outgoing, impact] {
            assert_eq!(r["edges"], json!([]));
            assert_eq!(r["complete"], false);
        }
    });
}

#[test]
fn uninitialized_is_unproven() {
    let src = "fn f() {} fn run() { let f; f(); }";
    with_files("rust-no-init", vec![rs("x.rs", src)], |root| {
        let r = call(
            root,
            "resolve",
            json!({"path":"x.rs","byte":src.rfind("f()").unwrap()}),
        )
        .unwrap();
        assert!(r["definition"].is_null(), "{r}");
    });
}

#[test]
fn variants_are_not_references() {
    let src = "fn f() {} enum E { f } fn run() { f(); }";
    with_files("rust-variant", vec![rs("x.rs", src)], |root| {
        let r = call(
            root,
            "references",
            json!({"path":"x.rs","byte":3,"scope":"."}),
        )
        .unwrap();
        assert_eq!(r["references"].as_array().unwrap().len(), 1, "{r}");
        let r = call(
            root,
            "resolve",
            json!({"path":"x.rs","byte":src.find("f }").unwrap()}),
        )
        .unwrap();
        assert!(r["definition"].is_null());
    });
}
