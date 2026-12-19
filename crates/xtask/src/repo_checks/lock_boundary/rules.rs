use proc_macro2::TokenTree;

const MODULES: &[&str] = &[
    "fs2",
    "windows_sys",
    "winapi",
    "libc",
    "os",
    "windows",
    "unix",
];
const CALLS: &[&str] = &[
    "lock_shared",
    "lock_exclusive",
    "try_lock",
    "try_lock_shared",
    "try_lock_exclusive",
    "unlock",
];
const TARGETS: &[&str] = &[
    "windows",
    "unix",
    "target_arch",
    "target_os",
    "target_family",
    "target_env",
    "target_vendor",
];

pub(super) fn rejected(name: &str, conditional: bool, next: Option<&TokenTree>) -> bool {
    let name = name.trim_start_matches("r#");
    if conditional && TARGETS.contains(&name) {
        return true;
    }
    match next {
        Some(TokenTree::Punct(p)) if p.as_char() == ':' => MODULES.contains(&name),
        Some(TokenTree::Group(_)) => CALLS.contains(&name),
        Some(TokenTree::Ident(alias)) if alias == "as" => MODULES.contains(&name),
        _ => matches!(name, "fs2" | "windows_sys" | "libc" | "winapi"),
    }
}
