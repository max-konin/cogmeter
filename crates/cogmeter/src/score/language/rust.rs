//! Rust.

use std::collections::HashSet;

use tree_sitter::Node;

use super::{children, text_of, walk, Depth, Language};
use crate::config::Category;

#[derive(Debug)]
pub(crate) struct Rust;

/// The adapter for `.rs`.
pub(super) fn for_path(path: &str) -> Option<&'static dyn Language> {
    let (_, extension) = path.rsplit_once('.')?;

    (extension == "rs").then_some(&Rust)
}

/// The arguments of these methods are closures: `Depth::DeeperInCallbacks`.
const ITERATOR_METHODS: [&str; 11] = [
    "map",
    "filter",
    "filter_map",
    "flat_map",
    "fold",
    "for_each",
    "find",
    "find_map",
    "position",
    "any",
    "all",
];

impl Language for Rust {
    fn grammar(&self) -> tree_sitter::Language {
        tree_sitter_rust::LANGUAGE.into()
    }

    /// `?` is free: it is the short way to pass an error on, and counting it
    /// would make `x?` cost the same as `x.unwrap()`.
    fn category(&self, node: Node<'_>, text: &str) -> Option<Category> {
        match node.kind() {
            // A `match` is one branch, however many arms it lists.
            "if_expression" | "match_expression" => Some(Category::Branch),
            // `let Some(x) = y else { return };`
            "let_declaration" => node
                .child_by_field_name("alternative")
                .map(|_| Category::Branch),
            "for_expression" | "while_expression" | "loop_expression" => Some(Category::Loop),
            "try_block" => Some(Category::Exception),
            "await_expression" | "yield_expression" => Some(Category::Suspend),
            "binary_expression" => {
                matches!(operator(node), Some("&&" | "||")).then_some(Category::Logical)
            }
            "assignment_expression" => Some(Category::Assignment),
            "compound_assignment_expr" => {
                is_counted_assignment(node).then_some(Category::Assignment)
            }
            "call_expression" => {
                let awaited = node
                    .parent()
                    .is_some_and(|p| p.kind() == "await_expression");

                let counts = !awaited && !is_constructor(node, text) && !is_accessor(node);

                counts.then_some(Category::Call)
            }
            "macro_invocation" => Some(Category::Call),
            "return_expression" => (node.named_child_count() > 0).then_some(Category::ReturnValue),
            _ if is_macro_token(node) => token_category(node, text),
            _ => None,
        }
    }

    /// `logger.info(...)` and `self.logger.info(...)`; for a macro, the crate it
    /// is called through (`log` in `log::info!`) or its own name (`println`).
    fn call_receiver<'a>(&self, call: Node<'_>, text: &'a str) -> Option<&'a str> {
        if call.kind() == "macro_invocation" {
            let mut name = call.child_by_field_name("macro")?;

            while let Some(path) = name.child_by_field_name("path") {
                name = path;
            }

            return Some(text_of(name, text));
        }

        let receiver = call
            .child_by_field_name("function")
            .filter(|f| f.kind() == "field_expression")
            .and_then(|f| f.child_by_field_name("value"))?;
        let name = match receiver.kind() {
            "identifier" => receiver,
            "field_expression" => receiver
                .child_by_field_name("value")
                .filter(|v| v.kind() == "self")
                .and_then(|_| receiver.child_by_field_name("field"))?,
            _ => return None,
        };

        Some(text_of(name, text))
    }

    fn depth_of_children(&self, node: Node<'_>, text: &str) -> Depth {
        match node.kind() {
            "if_expression" | "for_expression" | "while_expression" | "loop_expression"
            | "match_arm" | "try_block" => Depth::Deeper,
            // In a macro: the block of an `if`, a loop or an arm.
            "token_tree" if opens_a_block(node, text) => Depth::Deeper,
            // The arguments of `xs.map(...)`, not the call: its receiver stays at
            // the same depth, so a chain costs no more than the same calls on
            // separate lines.
            "arguments" => {
                let takes_closure = node
                    .parent()
                    .and_then(|call| call.child_by_field_name("function"))
                    .filter(|f| f.kind() == "field_expression")
                    .and_then(|f| f.child_by_field_name("field"))
                    .is_some_and(|m| ITERATOR_METHODS.contains(&text_of(m, text)));

                if takes_closure {
                    Depth::DeeperInCallbacks
                } else {
                    Depth::Same
                }
            }
            _ => Depth::Same,
        }
    }

    fn is_function(&self, node: Node<'_>) -> bool {
        matches!(node.kind(), "function_item" | "closure_expression")
    }

    /// A method is named with its type, `Order::total`: two types of one file
    /// often have a method of the same name.
    fn function_name(&self, node: Node<'_>, text: &str) -> String {
        if node.kind() == "closure_expression" {
            return node
                .parent()
                .filter(|p| p.kind() == "let_declaration")
                .and_then(|p| p.child_by_field_name("pattern"))
                .filter(|p| p.kind() == "identifier")
                .map_or_else(|| "<anon>".to_owned(), |p| text_of(p, text).to_owned());
        }

        let name = node
            .child_by_field_name("name")
            .map_or("<anon>", |name| text_of(name, text));
        let owner = node
            .parent()
            .filter(|p| p.kind() == "declaration_list")
            .and_then(|p| p.parent())
            .and_then(|owner| match owner.kind() {
                "impl_item" => owner.child_by_field_name("type"),
                "trait_item" => owner.child_by_field_name("name"),
                _ => None,
            })
            // `Stack<T>` is `Stack`.
            .map(|owner| owner.child_by_field_name("type").unwrap_or(owner));

        match owner {
            Some(owner) => format!("{}::{name}", text_of(owner, text)),
            None => name.to_owned(),
        }
    }

    /// A function starts at its first attribute.
    fn function_start_line(&self, node: Node<'_>) -> usize {
        let mut start = node.start_position().row;
        let mut previous = node.prev_sibling();

        while let Some(sibling) = previous {
            match sibling.kind() {
                "attribute_item" => start = sibling.start_position().row,
                "line_comment" | "block_comment" => {}
                _ => break,
            }

            previous = sibling.prev_sibling();
        }

        start + 1
    }

    /// The values of top-level `const` and `static` items with no imperative code.
    fn declarative_roots(&self, root: Node<'_>, _text: &str) -> HashSet<usize> {
        children(root)
            .filter(|item| matches!(item.kind(), "const_item" | "static_item"))
            .filter_map(|item| item.child_by_field_name("value"))
            .filter(|value| !has_imperative(*value))
            .map(|value| value.id())
            .collect()
    }

    fn is_else_if(&self, node: Node<'_>) -> bool {
        node.kind() == "if_expression" && node.parent().is_some_and(|p| p.kind() == "else_clause")
    }

    /// `#[cfg(test)] mod tests { ... }`: the tests of a file live in the file.
    fn is_skipped(&self, node: Node<'_>, text: &str) -> bool {
        matches!(node.kind(), "mod_item" | "function_item")
            && attributes(node).any(|a| text_of(a, text) == "#[cfg(test)]")
    }
}

/// The attributes written before `node`.
fn attributes(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    std::iter::successors(node.prev_sibling(), Node::prev_sibling)
        .take_while(|s| {
            matches!(
                s.kind(),
                "attribute_item" | "line_comment" | "block_comment"
            )
        })
        .filter(|s| s.kind() == "attribute_item")
}

/// Whether `node` is a token of a macro call. The grammar does not parse what a
/// macro holds, as only the macro knows its syntax: it is a list of tokens and
/// of groups in brackets. The tokens of a `macro_rules!` body are a template
/// and are not read.
fn is_macro_token(node: Node<'_>) -> bool {
    let mut owners =
        std::iter::successors(node.parent(), Node::parent).skip_while(|n| n.kind() == "token_tree");

    node.parent().is_some_and(|p| p.kind() == "token_tree")
        && owners
            .next()
            .is_some_and(|n| n.kind() == "macro_invocation")
}

/// What a token of a macro call counts as. A guess from the tokens around it,
/// by the rules of plain code: most macros take plain expressions.
fn token_category(token: Node<'_>, text: &str) -> Option<Category> {
    match token.kind() {
        "if" | "match" => Some(Category::Branch),
        "for" | "while" | "loop" => Some(Category::Loop),
        "identifier" => is_token_call(token, text).then_some(Category::Call),
        // After a value it is an operator; after `(`, `,` or `=` the `||` opens
        // a closure and `&&` takes a reference twice.
        _ => {
            let joins_values = matches!(text_of(token, text), "&&" | "||")
                && token.prev_sibling().is_some_and(|p| p.is_named());

            joins_values.then_some(Category::Logical)
        }
    }
}

/// `name(args)` or `name!(...)` among the tokens of a macro. As in plain code,
/// `Some(x)` and a method with no arguments are not calls.
fn is_token_call(name: Node<'_>, text: &str) -> bool {
    let Some(next) = name.next_sibling() else {
        return false;
    };
    let is_group = |n: Node<'_>| n.kind() == "token_tree";

    if text_of(next, text) == "!" {
        return next.next_sibling().is_some_and(is_group);
    }

    is_group(next)
        && text_of(next, text).starts_with('(')
        && next.child_count() > 2
        && !text_of(name, text).starts_with(char::is_uppercase)
        && name.prev_sibling().is_none_or(|p| p.kind() != "fn")
}

/// Whether a `{ }` group of tokens is the block of an `if`, a loop, an `else` or
/// an arm (`=> { }`): the tokens before it, back to the last `;` or block, say.
fn opens_a_block(group: Node<'_>, text: &str) -> bool {
    let is_block = |n: Node<'_>| n.kind() == "token_tree" && text_of(n, text).starts_with('{');

    is_block(group)
        && std::iter::successors(group.prev_sibling(), Node::prev_sibling)
            .take_while(|n| text_of(*n, text) != ";" && !is_block(*n))
            .any(|n| {
                matches!(n.kind(), "if" | "for" | "while" | "loop" | "else")
                    || text_of(n, text) == "=>"
            })
}

fn has_imperative(node: Node<'_>) -> bool {
    let mut found = false;

    walk(std::iter::once(node), |node, _| {
        found = found
            || match node.kind() {
                "if_expression"
                | "match_expression"
                | "for_expression"
                | "while_expression"
                | "loop_expression"
                | "await_expression"
                | "assignment_expression" => true,
                "compound_assignment_expr" => is_counted_assignment(node),
                _ => false,
            };
        (!found).then_some(0)
    });
    found
}

fn operator(node: Node<'_>) -> Option<&str> {
    node.child_by_field_name("operator").map(|op| op.kind())
}

/// `+=`, `-=`, `*=`, `/=` count; `%=`, `|=` and the rest do not.
fn is_counted_assignment(node: Node<'_>) -> bool {
    matches!(operator(node), Some("+=" | "-=" | "*=" | "/="))
}

/// `xs.iter()`, `name.to_owned()`, `list.len()`: a method called with no
/// arguments reads or converts a value. Rust writes as calls what other
/// languages write as a property or not at all.
fn is_accessor(call: Node<'_>) -> bool {
    let is_method = call
        .child_by_field_name("function")
        // `xs.collect::<Vec<_>>()`
        .map(|f| f.child_by_field_name("function").unwrap_or(f))
        .is_some_and(|f| f.kind() == "field_expression");
    let no_arguments = call
        .child_by_field_name("arguments")
        .is_some_and(|a| a.named_child_count() == 0);

    is_method && no_arguments
}

/// `Some(x)`, `Ok(x)`, `Money::Cents(5)`: a tuple struct or an enum variant is
/// written as a call, but it builds a value and runs no code.
fn is_constructor(call: Node<'_>, text: &str) -> bool {
    call.child_by_field_name("function")
        .filter(|f| matches!(f.kind(), "identifier" | "scoped_identifier"))
        .map(|f| f.child_by_field_name("name").unwrap_or(f))
        .is_some_and(|name| text_of(name, text).starts_with(char::is_uppercase))
}

#[cfg(test)]
mod tests {
    use crate::{config::Config, score::Source};

    /// Qualified name and score of each function of a fixture, in source order.
    fn functions(file: &str, text: &str, config: &Config) -> Vec<(String, String)> {
        Source::parse(file, text.to_owned())
            .unwrap()
            .count_functions(config)
            .into_iter()
            .map(|f| (f.qualified_name, f.nested_ops.to_string()))
            .collect()
    }

    fn names(file: &str, text: &str) -> Vec<String> {
        functions(file, text, &Config::default())
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    fn score(file: &str, text: &str, config: &Config, function: &str) -> String {
        let functions = functions(file, text, config);
        let (_, score) = functions.iter().find(|(name, _)| name == function).unwrap();

        score.clone()
    }

    const NAMES: &str = include_str!("../../../tests/fixtures/rust/head/src/names.rs");
    const NOISE: &str = include_str!("../../../tests/fixtures/rust/head/src/noise.rs");
    const CHAINS: &str = include_str!("../../../tests/fixtures/rust/head/src/chains.rs");
    const QUIRKS: &str = include_str!("../../../tests/fixtures/rust/head/src/quirks.rs");

    #[test]
    fn functions_get_qualified_names() {
        assert_eq!(
            names("names.rs", NAMES),
            [
                "free",
                "Order::total",
                "Order::total.add",
                "Cart::total",
                "Order::fmt",
                "Shape::double",
                "outer",
                "outer.inner",
                "charge",
            ]
        );
    }

    #[test]
    fn an_attribute_starts_its_function() {
        let source = Source::parse("names.rs", NAMES.to_owned()).unwrap();
        let functions = source.count_functions(&Config::default());
        let method = functions
            .iter()
            .find(|f| f.qualified_name == "Order::total")
            .unwrap();

        // A review link to a function with attributes lands on the first of them.
        assert_eq!(method.start_line, 11);
    }

    #[test]
    fn an_else_if_is_as_deep_as_its_if() {
        const CONTROL_FLOW: &str =
            include_str!("../../../tests/fixtures/rust/head/src/control_flow.rs");

        // `if`, `else if` and `else` are three branches of one list: each `if`
        // costs 1 and the call inside each branch costs 2.
        assert_eq!(
            score(
                "control_flow.rs",
                CONTROL_FLOW,
                &Config::default(),
                "branches"
            ),
            "8"
        );
    }

    #[test]
    fn side_effect_receivers_are_free() {
        let listed = Config::from_toml("side_effect_receivers = [\"log\", \"println\"]\n").unwrap();

        // `load` calls log::info! and println!, `run` calls self.log.info() and log.info().
        for function in ["load", "Service::run"] {
            assert_eq!(score("noise.rs", NOISE, &Config::default(), function), "4");
            assert_eq!(score("noise.rs", NOISE, &listed, function), "2");
        }
    }

    #[test]
    fn closure_arguments_nest_only_when_the_policy_says_so() {
        // `xs.iter().fold(start(), add)`: start() sits one level deeper.
        let flat = Config::from_toml("[nesting]\nhof_callbacks = false\n").unwrap();

        assert_eq!(
            score("chains.rs", CHAINS, &Config::default(), "argument"),
            "4"
        );
        assert_eq!(score("chains.rs", CHAINS, &flat, "argument"), "3");
    }

    #[test]
    fn the_tests_of_a_file_are_not_scored() {
        assert_eq!(names("quirks.rs", QUIRKS), ["wrap", "typed", "accessors"]);
    }

    #[test]
    fn the_tokens_of_a_macro_are_read() {
        const MACROS: &str = include_str!("../../../tests/fixtures/rust/head/src/macros.rs");

        assert_eq!(
            functions("macros.rs", MACROS, &Config::default()),
            [
                ("plain", "1"),
                // `price(order)`; not `order.total()`, not `Money::Cents(5)`.
                ("with_calls", "2"),
                // Two macros, `&&`, `check(order)` and `||`; not the `||` of the closure.
                ("with_logic", "5"),
                // The macro, `if` in the block of an arm (2), `skip` in the block
                // of the `if` (3) and `sleep`.
                ("with_blocks", "7"),
            ]
            .map(|(name, score)| (name.to_owned(), score.to_owned()))
        );
    }

    #[test]
    fn a_method_without_arguments_is_not_a_call() {
        // Of ten calls only `unwrap_or(fallback())`, `fallback()` and `reserve(count)` count.
        assert_eq!(
            score("quirks.rs", QUIRKS, &Config::default(), "accessors"),
            "3"
        );
    }
}
