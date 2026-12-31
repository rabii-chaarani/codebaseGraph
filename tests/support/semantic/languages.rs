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
