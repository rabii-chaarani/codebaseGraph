use super::{parse_named_tree, profile, LanguageProfile};
use crate::api::NamedTree;
use tree_sitter::{Node, Parser};
use tree_sitter_language::LanguageFn;

pub(super) fn compare(config: LanguageProfile, grammar: LanguageFn, source: &str) {
    let mut parser = Parser::new();
    parser.set_language(&grammar.into()).unwrap();
    let native = parser.parse(source, None).unwrap();
    let result = parse_named_tree(source, &config).unwrap();
    let mut check = Check {
        result: &result,
        next: 0,
        missing: 0,
    };
    check.walk(native.root_node(), None, 0, None, &mut 0);
    assert_eq!(check.next, result.nodes.len());
    assert_eq!(check.missing, result.missing_tokens.len());
}

struct Check<'a> {
    result: &'a NamedTree,
    next: usize,
    missing: usize,
}

impl Check<'_> {
    fn walk(
        &mut self,
        n: Node,
        parent: Option<usize>,
        raw: usize,
        field: Option<&str>,
        sibling: &mut usize,
    ) {
        let retained = parent.is_none() || n.is_named();
        let index = self.next;
        let mut first = 0;
        let (owner, count) = if retained {
            let r = &self.result.nodes[index];
            assert_eq!(
                (r.parent, r.child_index, r.field, r.sibling),
                (parent, raw, field, *sibling)
            );
            assert_eq!((r.kind, &r.bytes), (n.kind(), &n.byte_range()));
            assert_eq!(
                r.lines,
                n.start_position().row + 1..=n.end_position().row + 1
            );
            assert_eq!(
                (r.missing, r.error, r.has_error),
                (n.is_missing(), n.is_error(), n.has_error())
            );
            self.next += 1;
            *sibling += 1;
            (Some(index), &mut first)
        } else {
            if n.is_missing() {
                let token = &self.result.missing_tokens[self.missing];
                assert_eq!(
                    (
                        Some(token.parent),
                        token.kind,
                        token.byte,
                        token.child_index,
                        token.field,
                    ),
                    (parent, n.kind(), n.start_byte(), raw, field)
                );
                self.missing += 1;
            }
            (parent, sibling)
        };
        for i in 0..n.child_count() {
            self.walk(
                n.child(i).unwrap(),
                owner,
                i,
                n.field_name_for_child(i as u32),
                count,
            );
        }
        if retained {
            assert_eq!(self.result.nodes[index].subtree_end, self.next);
        }
    }
}

#[test]
fn recovery_and_empty_source() {
    for source in ["", "fn f( { ???", "fn f() { let x = 1 }"] {
        compare(profile("rust"), tree_sitter_rust::LANGUAGE, source);
    }
    let tree = parse_named_tree("fn f() { let x = 1 }", &profile("rust")).unwrap();
    assert_eq!(tree.missing_tokens[0].kind, ";");
}
