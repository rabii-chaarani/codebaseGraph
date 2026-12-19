use super::rules::rejected;
use proc_macro2::{TokenStream, TokenTree};

pub(super) fn forbidden(stream: TokenStream) -> bool {
    scan(stream, false)
}

fn scan(stream: TokenStream, conditional: bool) -> bool {
    let mut tokens = stream.into_iter().peekable();
    let mut cfg = false;
    let mut declaration = false;
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Group(group) if scan(group.stream(), conditional || cfg) => return true,
            TokenTree::Ident(ident) => {
                let name = ident.to_string();
                if !declaration && rejected(&name, conditional, tokens.peek()) {
                    return true;
                }
                cfg = matches!(name.as_str(), "cfg" | "cfg_attr");
                declaration = name == "fn";
            }
            _ => {}
        }
    }
    false
}
