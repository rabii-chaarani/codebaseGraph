use super::*;

fn ts(path: &str, source: &str) -> SyntaxInput {
    SyntaxInput {
        path: path.into(),
        source: source.into(),
        fingerprint: syntax_fingerprint("typescript").unwrap(),
        profile: codebase_graph::protocol::LanguageProfile {
            language: "typescript".into(),
            grammar_package: "tree_sitter_typescript".into(),
            grammar_version: "tree_sitter_typescript@0.23.2".into(),
            suffixes: vec![],
            root_node_types: vec![],
        },
    }
}

#[test]
fn alias_and_local_shadowing() {
    let src = r#"import { validate as check } from "./auth";
export function run(x: number) {const y=x; return check(y);}
function hidden(check: any) {check();}"#;
    let lib = "export function validate(x: number){return x;}";
    with_files(
        "ts",
        vec![ts("src/app.ts", src), ts("src/auth.ts", lib)],
        |root| {
            let read = |s: &str| {
                call(
                    root,
                    "resolve",
                    json!({"path":"src/app.ts","byte":src.find(s).unwrap()}),
                )
                .unwrap()
            };
            assert_eq!(read("x;")["evidence"], "parameter");
            assert_eq!(read("y)")["evidence"], "local");
            assert_eq!(read("check(y)")["definition"]["id"]["path"], "src/auth.ts");
            assert_eq!(read("check();")["evidence"], "parameter");
            let outgoing = call(
                root,
                "calls",
                json!({"path":"src/app.ts","byte":src.find("run").unwrap()}),
            )
            .unwrap();
            assert_eq!(outgoing["edges"][0]["callee"]["preview"], "validate");
            let args =
                json!({"path":"src/auth.ts","byte":lib.find("validate").unwrap(),"scope":"src"});
            let refs = call(root, "references", args.clone()).unwrap();
            assert_eq!(refs["references"].as_array().unwrap().len(), 1, "{refs}");
            let impact = call(root, "impact", args).unwrap();
            assert_eq!(
                impact["affected"][0]["definition"]["preview"], "run",
                "{impact}"
            );
            assert_eq!(impact["affected"].as_array().unwrap().len(), 1);
        },
    );
}
#[test]
fn uncertain_imports() {
    for (prefix, export, dup) in [
        ("import type { f }", "export", false),
        ("import { type f }", "export", false),
        ("import { f }", "export default", false),
        ("import { f }", "export", true),
    ] {
        let src = format!(r#"{prefix} from "./lib"; function run(){{ f(); }}"#);
        let lib = format!("{export} function f(){{}}");
        let mut files = vec![ts("app.ts", &src), ts("lib.ts", &lib)];
        if dup {
            files.push(ts("lib/index.ts", &lib));
        }
        with_files("ts-uncertain", files, |root| {
            let r = call(
                root,
                "resolve",
                json!({"path":"app.ts","byte":src.rfind("f()").unwrap()}),
            )
            .unwrap();
            assert_eq!(
                r["status"],
                if dup { "ambiguous" } else { "unsupported" },
                "{r}"
            );
        });
    }
}

#[test]
fn nested_var_blocks_false_edge() {
    let src = "function f(){} function run(){ if(true){ var f=other; } f(); }";
    with_files("ts-var", vec![ts("app.ts", src)], |root| {
        let r = call(
            root,
            "calls",
            json!({"path":"app.ts","byte":src.find("run").unwrap()}),
        )
        .unwrap();
        assert_eq!(r["edges"], json!([]));
        assert_eq!(r["complete"], false);
    });
}

#[test]
fn unrelated_parameters_stay_in_their_scope() {
    for prefix in [
        "const callback = (x: number) => 0;",
        "const callback = function(x: number){return x;};",
        "type Callback = (x: number) => number;",
    ] {
        let src = format!("{prefix} function run(){{ return x; }}");
        with_files("ts-sibling", vec![ts("app.ts", &src)], |root| {
            let r = call(
                root,
                "resolve",
                json!({"path":"app.ts","byte":src.rfind('x').unwrap()}),
            )
            .unwrap();
            assert_eq!(r["status"], "unresolved", "{r}");
        });
    }
}

#[test]
fn default_arguments_belong_to_nested_callee() {
    let src = "function f() {} function outer() { function inner(x = f()) {} }";
    with_files("ts-default", vec![ts("app.ts", src)], |root| {
        let r = call(
            root,
            "calls",
            json!({"path":"app.ts","byte":src.find("outer").unwrap()}),
        )
        .unwrap();
        assert_eq!(r["edges"], json!([]));
        let r = call(
            root,
            "impact",
            json!({"path":"app.ts","byte":src.find("f()").unwrap(),"scope":"."}),
        )
        .unwrap();
        assert_eq!(r["edges"], json!([]));
    });
}

#[test]
fn shorthand_property_reads_follow_the_value_binding() {
    let lib = "export function f() {} const obj = { f }; const keyed = { f: 1 };";
    let app = r#"import { f as g } from "./lib";
const obj = { g };
function hidden(g: number) { return { g }; }
const keyed = { g: 2 };"#;
    with_files(
        "ts-shorthand",
        vec![ts("lib.ts", lib), ts("app.ts", app)],
        |root| {
            let byte = lib.find("f()").unwrap();
            let r = call(
                root,
                "references",
                json!({"path":"lib.ts","byte":byte,"scope":"."}),
            )
            .unwrap();
            assert_eq!(r["complete"], true, "{r}");
            let refs = r["references"].as_array().unwrap();
            assert_eq!(refs.len(), 2, "{r}");
            for (path, src, token) in [("lib.ts", lib, "f }"), ("app.ts", app, "g };\nfunction")] {
                let resolved = call(
                    root,
                    "resolve",
                    json!({"path":path,"byte":src.find(token).unwrap()}),
                )
                .unwrap();
                assert_eq!(resolved["definition"]["id"]["path"], "lib.ts");
                assert_eq!(resolved["definition"]["bytes"]["start"], byte);
                let hit = call(
                    root,
                    "context",
                    json!({"path":path,"byte":src.find(token).unwrap()}),
                )
                .unwrap();
                assert!(refs
                    .iter()
                    .any(|entry| entry["site"] == hit["nodes"][0]["id"]));
            }
        },
    );
}
