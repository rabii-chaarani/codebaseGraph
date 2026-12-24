use crate::protocol::LanguageProfile;
use tree_sitter_language::LanguageFn;

pub(super) struct Grammar {
    pub(super) language: &'static str,
    package: Option<&'static str>,
    pub function: LanguageFn,
    pub types: &'static str,
}

macro_rules! grammar {
    ($name:literal, $module:ident) => {
        Grammar {
            language: $name,
            package: Some(stringify!($module)),
            function: $module::LANGUAGE,
            types: $module::NODE_TYPES,
        }
    };
}

// First match wins, including for profiles with conflicting package and language.
const GRAMMARS: &[Grammar] = &[
    grammar!("c", tree_sitter_c),
    grammar!("cpp", tree_sitter_cpp),
    grammar!("css", tree_sitter_css),
    grammar!("fortran", tree_sitter_fortran),
    grammar!("go", tree_sitter_go),
    grammar!("html", tree_sitter_html),
    grammar!("javascript", tree_sitter_javascript),
    grammar!("python", tree_sitter_python),
    grammar!("rust", tree_sitter_rust),
    Grammar {
        language: "tsx",
        package: None,
        function: tree_sitter_typescript::LANGUAGE_TSX,
        types: tree_sitter_typescript::TSX_NODE_TYPES,
    },
    Grammar {
        language: "typescript",
        package: Some("tree_sitter_typescript"),
        function: tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
        types: tree_sitter_typescript::TYPESCRIPT_NODE_TYPES,
    },
    Grammar {
        language: "webassembly",
        package: Some("tree_sitter_wat"),
        function: crate::parser::wat::LANGUAGE,
        types: crate::parser::wat::NODE_TYPES,
    },
];

pub(super) fn lookup(profile: &LanguageProfile) -> Option<&'static Grammar> {
    GRAMMARS.iter().find(|g| {
        g.language == profile.language || g.package == Some(profile.grammar_package.as_str())
    })
}
