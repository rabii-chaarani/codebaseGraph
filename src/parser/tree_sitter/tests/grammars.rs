use super::comparison::compare;
use super::profile;

#[test]
fn native_grammars() {
    for (language, grammar, source) in [
        ("c", tree_sitter_c::LANGUAGE, "int a(int x) { return x; }"),
        (
            "cpp",
            tree_sitter_cpp::LANGUAGE,
            "namespace N { class X {}; }",
        ),
        ("css", tree_sitter_css::LANGUAGE, "a { width: 1px; }"),
        (
            "fortran",
            tree_sitter_fortran::LANGUAGE,
            "program p\nend program p\n",
        ),
        ("go", tree_sitter_go::LANGUAGE, "package p\nfunc f() {}\n"),
        ("html", tree_sitter_html::LANGUAGE, "<a href='x'>é</a>"),
        (
            "javascript",
            tree_sitter_javascript::LANGUAGE,
            "let x = (a,b) => a + b;",
        ),
        (
            "javascript",
            tree_sitter_javascript::LANGUAGE,
            "const x = <A a={1}/>;",
        ),
        (
            "python",
            tree_sitter_python::LANGUAGE,
            "def f(é):\r\n    return é\r\n",
        ),
        (
            "rust",
            tree_sitter_rust::LANGUAGE,
            "fn f(){ let x = (1,2); }",
        ),
        (
            "webassembly",
            crate::parser::wat::LANGUAGE,
            "(module (func $f))",
        ),
    ] {
        compare(profile(language), grammar, source);
    }
}

#[test]
fn tsx_takes_precedence_over_package() {
    use tree_sitter_typescript::{LANGUAGE_TSX, LANGUAGE_TYPESCRIPT};
    for (language, grammar, source) in [
        ("typescript", LANGUAGE_TYPESCRIPT, "type T = number;"),
        ("tsx", LANGUAGE_TSX, "const a: T = <A/>;"),
    ] {
        let mut config = profile(language);
        config.grammar_package = "tree_sitter_typescript".into();
        compare(config, grammar, source);
    }
}

#[test]
fn package_backed_aliases_select_the_existing_grammar() {
    for (language, package, grammar, source) in [
        (
            "custom",
            "tree_sitter_rust",
            tree_sitter_rust::LANGUAGE,
            "fn f() {}",
        ),
        (
            "wat",
            "tree_sitter_wat",
            crate::parser::wat::LANGUAGE,
            "(module (func))",
        ),
    ] {
        let mut config = profile(language);
        config.grammar_package = package.into();
        compare(config, grammar, source);
    }

    let mut typescript_alias = profile("custom");
    typescript_alias.grammar_package = "tree_sitter_typescript".into();
    compare(
        typescript_alias,
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
        "type Alias = number; const value = <number>x;",
    );
}
