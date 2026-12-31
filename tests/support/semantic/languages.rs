use super::*;

fn input(language: &str, path: &str, src: &str) -> SyntaxInput {
    let (package, version) = match language {
        "javascript" => ("javascript", "0.25.0"),
        "tsx" => ("typescript", "0.23.2"),
        _ => panic!("unknown test language {language}"),
    };
    let grammar_package = format!("tree_sitter_{package}");
    SyntaxInput {
        path: path.into(),
        source: src.into(),
        fingerprint: syntax_fingerprint(language).unwrap(),
        profile: codebase_graph::protocol::LanguageProfile {
            language: language.into(),
            grammar_version: format!("{grammar_package}@{version}"),
            grammar_package,
            suffixes: vec![],
            root_node_types: vec![],
        },
    }
}

fn resolve(root: &Path, path: &str, byte: usize) -> Value {
    call(root, "resolve", json!({"path":path,"byte":byte})).unwrap()
}

fn edges(root: &Path, target: &str, at: usize, caller: &str, from: usize) {
    let selected = json!({"path":target,"byte":at,"scope":"."});
    let refs = call(root, "references", selected.clone()).unwrap();
    assert_eq!(refs["references"].as_array().unwrap().len(), 1, "{refs}");
    let mut incoming = selected.clone();
    incoming["direction"] = json!("incoming");
    let reverse = call(root, "calls", incoming).unwrap();
    let out = call(root, "calls", json!({"path":caller,"byte":from})).unwrap();
    for result in [&out, &reverse] {
        assert_eq!(result["complete"], true, "{result}");
        assert_eq!(result["edges"].as_array().unwrap().len(), 1, "{result}");
        assert_eq!(result["edges"][0]["callee"]["bytes"]["start"], at);
        assert_eq!(result["edges"][0]["caller"]["bytes"]["start"], from);
    }
    assert_eq!(out["edges"][0]["site"], reverse["edges"][0]["site"]);
    let impact = call(root, "impact", selected).unwrap();
    assert_eq!(
        impact["affected"][0]["definition"]["id"],
        out["edges"][0]["caller"]["id"]
    );
}

#[test]
fn web_aliases() {
    for (lang, ext, body) in [
        ("javascript", "js", "check(y)"),
        ("tsx", "tsx", "<check>{check(y)}</check>"),
    ] {
        let src = format!(
            r#"import {{ f as check }} from "./lib";
function run(x) {{ const y=x; return {body}; }}
function hidden(check) {{ return check(); }}"#
        );
        let lib = "export function f() {}";
        let app = format!("app.{ext}");
        let path = format!("lib.{ext}");
        with_files(
            lang,
            vec![input(lang, &app, &src), input(lang, &path, lib)],
            |root| {
                assert_eq!(
                    resolve(root, &app, src.find("x;").unwrap())["evidence"],
                    "parameter"
                );
                assert_eq!(
                    resolve(root, &app, src.find("y)").unwrap())["evidence"],
                    "local"
                );
                assert_eq!(
                    resolve(root, &app, src.find("check(y)").unwrap())["definition"]["id"]["path"],
                    path
                );
                edges(
                    root,
                    &path,
                    lib.find("f()").unwrap(),
                    &app,
                    src.find("run").unwrap(),
                );
            },
        );
    }
}

#[test]
fn web_patterns_cannot_fall_through() {
    for lang in ["javascript", "tsx"] {
        let src = "function f(){} function run({f}){return f();}";
        with_files("web-pattern", vec![input(lang, "app", src)], |root| {
            let r = resolve(root, "app", src.rfind("f()").unwrap());
            assert_eq!(r["status"], "unsupported", "{r}");
        });
    }
}

#[test]
fn jsx_name_descendants_are_not_reads() {
    for lang in ["javascript", "tsx"] {
        let src = "function ns(){} function run(){return <ns:tag value={ns()}/>;}";
        with_files("jsx-name", vec![input(lang, "app", src)], |root| {
            assert!(resolve(root, "app", src.find("ns:").unwrap())["definition"].is_null());
            edges(
                root,
                "app",
                src.find("ns()").unwrap(),
                "app",
                src.find("run").unwrap(),
            );
        });
    }
}
#[test]
fn switch_names_stay_inside_the_switch() {
    for lang in ["javascript", "tsx"] {
        let src="function f(){} function run(n){switch(n){case 1: let f=other; f(); break;} return f();}";
        with_files("switch-name", vec![input(lang, "app", src)], |root| {
            let outside = resolve(root, "app", src.rfind("f()").unwrap());
            assert_eq!(outside["evidence"], "function", "{outside}");
            assert_eq!(
                resolve(root, "app", src.find("f(); break").unwrap())["evidence"],
                "local"
            );
        });
    }
}

#[test]
fn dynamic_scope_has_no_confirmed_edge() {
    let src = "function f(){} function run(obj){with(obj){f();}}";
    with_files(
        "dynamic-js",
        vec![input("javascript", "app.js", src)],
        |root| {
            let outgoing = call(
                root,
                "calls",
                json!({"path":"app.js","byte":src.find("run").unwrap()}),
            )
            .unwrap();
            let impact = call(
                root,
                "impact",
                json!({"path":"app.js","byte":src.find("f()").unwrap(),"scope":"."}),
            )
            .unwrap();
            for r in [outgoing, impact] {
                assert_eq!(r["edges"], json!([]));
                assert_eq!(r["complete"], false);
            }
        },
    );
}
#[test]
fn jsx_member_tag_is_markup() {
    let src = "function UI(){} function run(){return <UI.Button value={UI()}/>;}";
    with_files("tsx-member", vec![input("tsx", "app.tsx", src)], |root| {
        assert!(resolve(root, "app.tsx", src.find("UI.").unwrap())["definition"].is_null());
        edges(
            root,
            "app.tsx",
            src.find("UI()").unwrap(),
            "app.tsx",
            src.find("run").unwrap(),
        );
    });
}
