use super::*;

fn input(language: &str, path: &str, src: &str) -> SyntaxInput {
    let (package, version) = match language {
        "javascript" => ("javascript", "0.25.0"),
        "tsx" | "typescript" => ("typescript", "0.23.2"),
        "go" => ("go", "0.25.0"),
        "c" => ("c", "0.24.2"),
        "cpp" => ("cpp", "0.23.4"),
        "fortran" => ("fortran", "0.6.0"),
        "webassembly" => ("wat", "0.1.0+e3769473"),
        "css" => ("css", "0.25.0"),
        "html" => ("html", "0.23.2"),
        "rust" => ("rust", "0.24.2"),
        "python" => ("python", "0.25.0"),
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

#[test]
fn systems_bindings() {
    for lang in ["go", "c", "cpp"] {
        let src = if lang == "go" {
            "package p\nfunc f(x int) int { y:=x; return y }\nfunc run() int {return f(1)}\nfunc top(){run()}"
        } else {
            "int f(int x) { int y=x; return y; } int run(){return f(1);} int top(){return run();}"
        };
        with_files(lang, vec![input(lang, "unit", src)], |root| {
            let pos = |s: &str| src.find(s).unwrap();
            let x = resolve(root, "unit", pos("x;"));
            assert_eq!(x["evidence"], "parameter", "{x}");
            let y = resolve(root, "unit", pos("return y") + 7);
            assert_eq!(y["evidence"], "local", "{y}");
            let hit = resolve(root, "unit", pos("f(1)"));
            assert_eq!(hit["definition"]["bytes"]["start"], pos("f("), "{hit}");
            edges(root, "unit", pos("f("), "unit", pos("run("));
            let r = call(
                root,
                "impact",
                json!({"path":"unit","byte":pos("f("),"depth":3,"scope":"."}),
            )
            .unwrap();
            assert_eq!(r["affected"][1]["definition"]["preview"], "top", "{r}");
        });
    }
}
#[test]
fn systems_indirect_calls() {
    for (lang, src) in [
        ("go", "package p\nfunc f(){}\nfunc run(f func()){ f() }"),
        (
            "c",
            "int f(int x){return x;} int run(int (*f)(int)){return f(0);}",
        ),
        (
            "cpp",
            "int f(){return 1;} int run(){auto f=[](){return 0;}; return f();}",
        ),
    ] {
        with_files("indirect", vec![input(lang, "unit", src)], |root| {
            let r = call(
                root,
                "calls",
                json!({"path":"unit","byte":src.find("run").unwrap()}),
            )
            .unwrap();
            assert_eq!(r["edges"], json!([]), "{r}");
            assert_eq!(r["complete"], false);
        });
    }
}
#[test]
fn systems_unproven_names() {
    for (lang, src) in [
        ("go", "package p\nfunc f(){}\nfunc run(){f:=func(){}; f()}"),
        ("c", "int run(){return f();} int f(){return 1;}"),
        (
            "cpp",
            "int f(int x){return x;} int f(){return 1;} int run(){return f();}",
        ),
    ] {
        with_files("uncertain", vec![input(lang, "unit", src)], |root| {
            let r = resolve(
                root,
                "unit",
                src.find("f();").or_else(|| src.rfind("f()")).unwrap(),
            );
            assert_ne!(r["evidence"], "function", "{r}");
        });
    }
}

#[test]
fn conditional_initializer_does_not_leak() {
    for statement in [
        "if f:=1; f>0 {}",
        "for f:=1; f>0; f-- {}",
        "switch f:=1; f {case 1:}",
    ] {
        let src = format!("package p\nfunc f(){{}}\nfunc run(){{ {statement} ; f() }}");
        with_files("go-init", vec![input("go", "app.go", &src)], |root| {
            let r = resolve(root, "app.go", src.rfind("f()").unwrap());
            assert_eq!(r["evidence"], "function", "{r}");
        });
    }
}

#[test]
fn prototype_parameters_never_escape_their_type() {
    for lang in ["c", "cpp"] {
        let src =
            "int f(void){return 0;} int run(void){ (void)sizeof(int (*)(int f)); return f(); }";
        with_files("prototype", vec![input(lang, "unit", src)], |root| {
            let r = resolve(root, "unit", src.rfind("f()").unwrap());
            assert_eq!(r["evidence"], "function", "{r}");
            edges(
                root,
                "unit",
                src.find("f(").unwrap(),
                "unit",
                src.find("run").unwrap(),
            );
        });
    }
}

#[test]
fn fortran_names() {
    let src="subroutine Foo(x)\ninteger :: x, y\ny = X\nend subroutine Foo\nsubroutine run()\ncall foo(1)\nend subroutine run\nsubroutine top()\ncall RUN()\nend subroutine\n";
    with_files("fortran", vec![input("fortran", "a.f90", src)], |root| {
        let pos = |s: &str| src.find(s).unwrap();
        assert_eq!(resolve(root, "a.f90", pos("X"))["evidence"], "parameter");
        assert_eq!(resolve(root, "a.f90", pos("y ="))["evidence"], "local");
        assert_eq!(
            resolve(root, "a.f90", pos("foo("))["definition"]["preview"],
            "Foo"
        );
        edges(root, "a.f90", pos("Foo("), "a.f90", pos("run("));
        let r = call(
            root,
            "impact",
            json!({"path":"a.f90","byte":0,"scope":".","depth":3}),
        )
        .unwrap();
        assert_eq!(r["affected"][1]["definition"]["preview"], "top", "{r}");
    });
}

#[test]
fn fortran_array_is_not_a_call() {
    let src="integer function f(x)\ninteger :: x\nf=x\nend function\nsubroutine run()\ninteger :: f(3), y\ny=f(2)\nend subroutine\n";
    with_files("array", vec![input("fortran", "a.f90", src)], |root| {
        let r = call(
            root,
            "calls",
            json!({"path":"a.f90","byte":src.find("run").unwrap()}),
        )
        .unwrap();
        assert_eq!(r["edges"], json!([]));
        assert_eq!(r["complete"], false);
    });
}

#[test]
fn wat_names() {
    let src="(module (func $f (param $x i32) (local $f i32) local.get $x local.set $f) (func $run (call $f (i32.const 0))) (func $top call $run))";
    with_files("wat", vec![input("webassembly", "a.wat", src)], |root| {
        let pos = |s: &str| src.find(s).unwrap();
        assert_eq!(
            resolve(root, "a.wat", pos("$x local"))["evidence"],
            "parameter"
        );
        assert_eq!(resolve(root, "a.wat", pos("$f)"))["evidence"], "local");
        assert_eq!(
            resolve(root, "a.wat", pos("$f (i32"))["definition"]["bytes"]["start"],
            pos("$f")
        );
        edges(root, "a.wat", pos("$f"), "a.wat", pos("$run"));
        let r = call(
            root,
            "impact",
            json!({"path":"a.wat","byte":pos("$f"),"scope":".","depth":3}),
        )
        .unwrap();
        assert_eq!(r["affected"][1]["definition"]["preview"], "$top", "{r}");
    });
}
#[test]
fn wat_unproven_targets() {
    for op in ["call 0", "i32.const 0 call_indirect (type 0)"] {
        let src = format!("(module (type (func)) (func $f) (func $run {op}))");
        with_files(
            "numeric",
            vec![input("webassembly", "a.wat", &src)],
            |root| {
                let r = call(
                    root,
                    "calls",
                    json!({"path":"a.wat","byte":src.find("$run").unwrap()}),
                )
                .unwrap();
                assert_eq!(r["edges"], json!([]));
                assert_eq!(r["complete"], false, "{r}");
                let r = call(
                    root,
                    "impact",
                    json!({"path":"a.wat","byte":src.find("$f").unwrap(),"scope":"."}),
                )
                .unwrap();
                assert_eq!(r["complete"], false, "{r}");
            },
        );
    }
}

#[test]
fn function_expression_from_a_fortran_program() {
    let src="integer function inc(x) result(r)\ninteger :: x\nr=x+1\nend function inc\nprogram main\ninteger :: y\ny=INC(1)\nend program main\n";
    with_files(
        "fortran-expression",
        vec![input("fortran", "a.f90", src)],
        |root| {
            edges(
                root,
                "a.f90",
                src.find("inc").unwrap(),
                "a.f90",
                src.find("main").unwrap(),
            );
        },
    );
}

#[test]
fn explicit_intrinsic_cannot_be_the_external_function() {
    let src="integer function abs(x)\ninteger :: x\nabs=42\nend function abs\nprogram main\nintrinsic :: abs\ninteger :: y\ny=abs(-1)\nend program main\n";
    with_files("intrinsic", vec![input("fortran", "a.f90", src)], |root| {
        let read = resolve(root, "a.f90", src.find("abs(-1)").unwrap());
        let out = call(
            root,
            "calls",
            json!({"path":"a.f90","byte":src.find("main").unwrap()}),
        )
        .unwrap();
        let impact = call(
            root,
            "impact",
            json!({"path":"a.f90","byte":src.find("abs(").unwrap(),"scope":"."}),
        )
        .unwrap();
        assert!(read["definition"].is_null(), "{read}");
        for r in [out, impact] {
            assert_eq!(r["edges"], json!([]), "{r}");
            assert_eq!(r["complete"], false);
        }
    });
}

#[test]
fn wat_trivia_is_not_an_operand() {
    for src in [
        "(module (func $f) (func $run call (; target ;) $f))",
        "(module (func (; declaration ;) $f) (func $run (call ;; target\n $f)))",
    ] {
        with_files(
            "wat-comment",
            vec![input("webassembly", "a.wat", src)],
            |root| {
                edges(
                    root,
                    "a.wat",
                    src.find("$f").unwrap(),
                    "a.wat",
                    src.find("$run").unwrap(),
                );
            },
        );
    }
}

#[test]
fn implicit_intrinsics_are_not_external_calls() {
    for (name,src) in [
("abs","integer function abs(x)\ninteger :: x\nabs=42\nend function abs\nprogram main\ninteger :: y\ny=ABS(-1)\nend program main\n"),
("random_number","subroutine random_number(x)\nreal :: x\nend subroutine\nprogram main\nreal :: y\ncall RANDOM_NUMBER(y)\nend program\n")
]{
with_files("implicit-intrinsic",vec![input("fortran","a.f90",src)],|root|{
let r=resolve(root,"a.f90",src.find(&name.to_ascii_uppercase()).unwrap());
assert!(r["definition"].is_null(),"{r}");
for (op,args) in [("calls",json!({"path":"a.f90","byte":src.find("main").unwrap()})),("impact",json!({"path":"a.f90","byte":src.find(name).unwrap(),"scope":"."}))]{
let r=call(root,op,args).unwrap();
assert_eq!(r["edges"],json!([]));assert_eq!(r["complete"],false);
}
});
}
}

#[test]
fn document_links() {
    for (lang,path,other,src,name) in [
        ("html","a.html","b.html",r##"<input ID=User><label for="User"></label><a href="#User">go</a><div class="User"></div><a href="else#User"></a>"##,"User"),
        ("css","a.css","b.css",":root{--User:red} a{color:var(--User);color:var(--x, var(--User));color:var(--x, --User)}","--User"),
    ] {
        with_files("local",vec![input(lang,path,src),input(lang,other,src)],|root|{
            let at=src.find(name).unwrap();
            let target=json!({"path":path,"byte":at,"scope":".","max_files":1});
            let refs=call(root,"references",target.clone()).unwrap();
            assert_eq!(refs["complete"],true,"{refs}");
            assert_eq!(refs["references"].as_array().unwrap().len(),2,"{refs}");
            for (i,(byte,_)) in src.match_indices(name).enumerate() {
                let result=resolve(root,path,byte);
                if i<=2 {
                    assert_eq!(result["definition"]["bytes"]["start"],at,"{result}");
                    assert_eq!(result["definition"]["id"]["path"],path);
                } else { assert!(result["definition"].is_null(),"{result}"); }
            }
            let impact=call(root,"impact",target).unwrap();
            assert_eq!(impact["complete"],false);
            assert_eq!(impact["affected"],json!([]));
            assert_eq!(impact["edges"],json!([]));
            assert!(call(root,"calls",json!({"path":path,"byte":at})).is_err());
        });
    }
}

#[test]
fn document_duplicates_and_case() {
    for (lang, path, src) in [
        (
            "html",
            "a.html",
            r##"<p id=x></p><i id=x></i><a href="#x"></a><label for=X></label>"##,
        ),
        (
            "css",
            "a.css",
            "a{--x:red} b{--x:blue;color:var(--x);color:var(--X)}",
        ),
    ] {
        with_files("duplicates", vec![input(lang, path, src)], |root| {
            for (byte, _) in src.match_indices('x') {
                assert_eq!(resolve(root, path, byte)["status"], "ambiguous");
            }
            assert_eq!(
                resolve(root, path, src.find('X').unwrap())["status"],
                "unresolved"
            );
        });
    }
}

#[test]
fn catalog_navigation() {
    let js = "function f(){} function run(){f();}";
    let c = "int f(){return 1;} int run(){return f();}";
    let cases = [
        ("c", c, "f("),
        ("cpp", c, "f("),
        ("css", "a{--f:red;color:var(--f)}", "--f"),
        (
            "fortran",
            "subroutine f()\nend subroutine\nsubroutine run()\ncall f()\nend subroutine\n",
            "f(",
        ),
        ("go", "package p\nfunc f(){}\nfunc run(){f()}\n", "f("),
        ("html", "<input id=f><label for=f></label>", "=f"),
        ("javascript", js, "f("),
        ("python", "def f(): pass\ndef run(): f()\n", "f("),
        ("rust", "fn f(){} fn run(){f();}", "f("),
        ("tsx", js, "f("),
        ("typescript", js, "f("),
        (
            "webassembly",
            "(module (func $f) (func $run call $f))",
            "$f",
        ),
    ];
    for (lang, src, token) in cases {
        let path = format!("example.{lang}");
        with_files(lang, vec![input(lang, &path, src)], |root| {
            let schema = call(root, "schema", json!({})).unwrap();
            assert_eq!(schema["languages"], json!(cases.map(|c| c.0)));
            let offset = usize::from(lang == "html");
            let at = src.find(token).unwrap() + offset;
            let result = resolve(root, &path, src.rfind(token).unwrap() + offset);
            assert_eq!(
                result["definition"]["bytes"]["start"], at,
                "{lang} {result}"
            );
            let refs = call(
                root,
                "references",
                json!({"path":path,"byte":at,"scope":"."}),
            )
            .unwrap();
            assert_eq!(
                refs["references"].as_array().unwrap().len(),
                1,
                "{lang} {refs}"
            );
        });
    }
}

#[test]
fn html_base_changes_fragment_targets() {
    let src = r##"<!doctype html><html><head><base href="other.html"></head><body><p id="x">x</p><a href="#x">go</a><label for="x"></label><div aria-labelledby="x"></div></body></html>"##;
    with_files("base", vec![input("html", "a.html", src)], |root| {
        let at = src.find("id=\"x").unwrap() + 4;
        let link = resolve(root, "a.html", src.find("#x").unwrap());
        assert_eq!(link["status"], "unsupported", "{link}");
        let refs = call(
            root,
            "references",
            json!({"path":"a.html","byte":at,"scope":"."}),
        )
        .unwrap();
        assert_eq!(refs["references"].as_array().unwrap().len(), 2, "{refs}");
        assert_eq!(refs["complete"], false, "{refs}");
    });
}
