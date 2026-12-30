use super::*;
#[test]
fn native_grammar_roundtrips() {
    for (language, source) in [
        ("c", "int a(int x) { return x; }"),
        ("cpp", "namespace N { class X {}; }"),
        ("css", "a { width: 1px; }"),
        ("fortran", "program p\nend program p\n"),
        ("go", "package p\nfunc f() {}\n"),
        ("html", "<a href='x'>é</a>"),
        ("javascript", "let x = (a,b) => a + b;"),
        ("javascript", "const x = <A a={1}/>;"),
        ("python", "def f(é):\r\n    return é\r\n"),
        ("rust", "fn f(){ let x = (1,2); }"),
        ("webassembly", "(module (func $f))"),
        ("typescript", "type T = number;"),
        ("tsx", "const a: T = <A/>;"),
    ] {
        check(language, source);
    }
}
#[test]
fn recovery_and_depth() {
    for source in ["", "fn f( { ???", "fn f() { let x = 1 }", "  \n\n  "] {
        check("rust", source);
    }
    check(
        "javascript",
        &format!("{}a{}", "(".repeat(8000), ")".repeat(8000)),
    );
    check("javascript", &format!("let {} = 1;", "é".repeat(300)));
}
#[test]
fn binds_the_resolved_grammar() {
    let mut p = profile("rust");
    p.grammar_package = "tree_sitter_c".into();
    assert!(parse_named_tree("", &p).is_err());
    assert!(TreeCodec::new(&p, [0; 32]).is_err());
    p.language = "custom".into();
    p.grammar_package = "tree_sitter_rust".into();
    let key = TreeCodec::new(&p, [0; 32]).unwrap().key([1; 32]);
    p.grammar_package = "tree_sitter_c".into();
    assert_ne!(key, TreeCodec::new(&p, [0; 32]).unwrap().key([1; 32]));
    for name in ["markdown", "mdx"] {
        p.language = name.into();
        assert!(parse_named_tree("", &p).is_err());
        assert!(TreeCodec::new(&p, [0; 32]).is_err());
    }
}

#[test]
fn preserves_native_error_leaf_without_descendant_error() {
    let source = "int main(void) { return f(/*x*/1, 2); }\r\n \0§ (]";
    let tree = parse_named_tree(source, &profile("c")).unwrap();
    assert!(tree.nodes.iter().any(|node| node.error && !node.has_error));
    check("c", source);
}
