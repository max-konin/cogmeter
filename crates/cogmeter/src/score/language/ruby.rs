//! Ruby.
//!
//! Known gap of the grammar (tree-sitter-ruby 0.23.1): a block passed on with
//! no name does not parse when a line break follows the `&` — `form x, &` with
//! no parentheses, or `&` on its own line before the `)`. `form(x, &)` on one
//! line parses. It is valid Ruby 3.1; such a file is listed under "Not fully
//! parsed" and scored on what parsed. Open upstream:
//! <https://github.com/tree-sitter/tree-sitter-ruby/issues/244> and
//! <https://github.com/tree-sitter/tree-sitter-ruby/issues/290>. When the
//! grammar is bumped, check whether this note still holds.

use std::collections::HashSet;

use tree_sitter::Node;

use super::{children, text_of, walk, Depth, Language};
use crate::config::Category;

#[derive(Debug)]
pub(crate) struct Ruby;

/// The adapter for `.rb` and `.rake`.
pub(super) fn for_path(path: &str) -> Option<&'static dyn Language> {
    let (_, extension) = path.rsplit_once('.')?;

    matches!(extension, "rb" | "rake").then_some(&Ruby)
}

/// The block and the arguments of these methods are callbacks:
/// `Depth::DeeperInCallbacks`.
const ITERATOR_METHODS: [&str; 24] = [
    "each",
    "each_with_index",
    "each_with_object",
    "times",
    "map",
    "flat_map",
    "collect",
    "select",
    "filter",
    "filter_map",
    "reject",
    "find",
    "detect",
    "find_index",
    "reduce",
    "inject",
    "any?",
    "all?",
    "none?",
    "sum",
    "count",
    "group_by",
    "sort_by",
    "partition",
];

impl Language for Ruby {
    fn grammar(&self) -> tree_sitter::Language {
        tree_sitter_ruby::LANGUAGE.into()
    }

    fn category(&self, node: Node<'_>, text: &str) -> Option<Category> {
        // The keyword `if` has the same kind as the node it opens.
        if !node.is_named() {
            return None;
        }

        match node.kind() {
            // A `case` is one branch, however many `when` it lists.
            "if" | "unless" | "elsif" | "if_modifier" | "unless_modifier" | "conditional"
            | "case" | "case_match" => Some(Category::Branch),
            "while" | "until" | "for" | "while_modifier" | "until_modifier" => Some(Category::Loop),
            "begin" => handles_errors(node).then_some(Category::Exception),
            "rescue" | "rescue_modifier" => Some(Category::Exception),
            "binary" => matches!(operator(node), Some("&&" | "||" | "and" | "or"))
                .then_some(Category::Logical),
            "assignment" => Some(Category::Assignment),
            // `%=`, `||=` and the rest do not count.
            "operator_assignment" => matches!(operator(node), Some("+=" | "-=" | "*=" | "/="))
                .then_some(Category::Assignment),
            "call" => call_category(node, text),
            // Not a suspension as in other languages: it calls the caller's block.
            "yield" => Some(Category::Call),
            "return" => (node.named_child_count() > 0).then_some(Category::ReturnValue),
            _ => None,
        }
    }

    /// `logger.info(...)`, `@logger.info(...)` and `self.logger.info(...)` are
    /// `logger`; `Rails.logger.info(...)` is `Rails.logger`; a call with no
    /// receiver is its own name (`puts`).
    fn call_receiver<'a>(&self, call: Node<'_>, text: &'a str) -> Option<&'a str> {
        let Some(receiver) = call.child_by_field_name("receiver") else {
            return method_name(call, text);
        };

        match receiver.kind() {
            "identifier" => Some(text_of(receiver, text)),
            "instance_variable" => text_of(receiver, text).strip_prefix('@'),
            "call" => match receiver.child_by_field_name("receiver")?.kind() {
                "self" => method_name(receiver, text),
                "constant" => Some(text_of(receiver, text)),
                _ => None,
            },
            _ => None,
        }
    }

    fn depth_of_children(&self, node: Node<'_>, text: &str) -> Depth {
        match node.kind() {
            "if" | "unless" | "elsif" | "if_modifier" | "unless_modifier" | "conditional"
            | "while" | "until" | "for" | "while_modifier" | "until_modifier" | "when"
            | "in_clause" | "rescue" => Depth::Deeper,
            "begin" if handles_errors(node) => Depth::Deeper,
            // The `else` of an `if` is already one level deeper, under the `if`.
            "else" if node.parent().is_some_and(|p| p.kind().starts_with("case")) => Depth::Deeper,
            // The block and the arguments of `xs.map`, not the call: its receiver
            // stays at the same depth, so a chain costs no more than the same
            // calls on separate lines.
            "block" | "do_block" | "argument_list" => {
                let Some(call) = node.parent().filter(|p| p.kind() == "call") else {
                    return Depth::Same;
                };
                let name = method_name(call, text);

                if name == Some("loop") && call.child_by_field_name("receiver").is_none() {
                    Depth::Deeper
                } else if name.is_some_and(|name| ITERATOR_METHODS.contains(&name)) {
                    Depth::DeeperInCallbacks
                } else {
                    Depth::Same
                }
            }
            _ => Depth::Same,
        }
    }

    /// Methods, lambdas and blocks. The block of `-> { }` is the body of its
    /// lambda, not a function of its own.
    fn is_function(&self, node: Node<'_>) -> bool {
        match node.kind() {
            "method" | "singleton_method" | "lambda" => true,
            "block" | "do_block" => node.parent().is_some_and(|p| p.kind() != "lambda"),
            _ => false,
        }
    }

    /// A method is named as Ruby names it, `Order#total` or `Order.find`: two
    /// classes of one file often have a method of the same name. A lambda or a
    /// proc takes the name it is assigned to.
    fn function_name(&self, node: Node<'_>, text: &str) -> String {
        let assigned = match node.kind() {
            "method" | "singleton_method" => return method_full_name(node, text),
            "lambda" => Some(node),
            // `lambda { }` and `proc { }`
            _ => node.parent().filter(|call| {
                call.child_by_field_name("receiver").is_none()
                    && matches!(method_name(*call, text), Some("lambda" | "proc"))
            }),
        };

        assigned
            .and_then(|value| value.parent())
            .filter(|p| p.kind() == "assignment")
            .and_then(|a| a.child_by_field_name("left"))
            .filter(|left| matches!(left.kind(), "identifier" | "constant"))
            .map_or_else(
                || "<anon>".to_owned(),
                |left| text_of(left, text).to_owned(),
            )
    }

    fn function_start_line(&self, node: Node<'_>) -> usize {
        node.start_position().row + 1
    }

    /// Constants with no imperative code, at the top of a file or in the body
    /// of a class or module: Ruby keeps most constants there. The whole
    /// assignment is the root, so its `=` is not counted on top.
    fn declarative_roots(&self, root: Node<'_>, text: &str) -> HashSet<usize> {
        let mut roots = HashSet::new();

        walk(children(root), |node, _| match node.kind() {
            "class" | "module" | "body_statement" => Some(0),
            "assignment" => {
                let is_constant = node
                    .child_by_field_name("left")
                    .is_some_and(|left| left.kind() == "constant");
                let value = node.child_by_field_name("right");

                if is_constant && value.is_some_and(|value| !has_imperative(value, text)) {
                    roots.insert(node.id());
                }

                None
            }
            _ => None,
        });

        roots
    }

    fn is_else_if(&self, node: Node<'_>) -> bool {
        node.is_named() && node.kind() == "elsif"
    }
}

/// What a call counts as. `order.total` is a call in the grammar, and so is
/// `xs.first`: a method called on a receiver with no arguments and no block
/// reads a value and is free, as an attribute is. The name says more than the
/// grammar: `ready?` asks and is free with or without a receiver, `save!` acts
/// and is a call. `raise` and `loop` are methods that are read as keywords;
/// `require` is an import.
fn call_category(call: Node<'_>, text: &str) -> Option<Category> {
    let has_block = call.child_by_field_name("block").is_some();
    let has_arguments = call
        .child_by_field_name("arguments")
        .is_some_and(|a| a.named_child_count() > 0);
    let name = method_name(call, text);

    if !has_arguments && !has_block {
        match name {
            Some(name) if name.ends_with('?') => return None,
            Some(name) if name.ends_with('!') => return Some(Category::Call),
            _ => {}
        }
    }

    if call.child_by_field_name("receiver").is_some() {
        return (has_arguments || has_block).then_some(Category::Call);
    }

    match name {
        Some("raise") => Some(Category::Exception),
        Some("loop") if has_block => Some(Category::Loop),
        Some("require" | "require_relative") => None,
        _ => Some(Category::Call),
    }
}

fn method_name<'a>(call: Node<'_>, text: &'a str) -> Option<&'a str> {
    call.child_by_field_name("method")
        .map(|method| text_of(method, text))
}

/// `Order#total`; `Order.find` for `def self.find` and inside `class << self`.
/// The nearest class or module names the method, not the whole nesting.
fn method_full_name(method: Node<'_>, text: &str) -> String {
    let name = method
        .child_by_field_name("name")
        .map_or("<anon>", |name| text_of(name, text));
    let mut separator = if method.kind() == "singleton_method" {
        '.'
    } else {
        '#'
    };

    for ancestor in std::iter::successors(method.parent(), Node::parent) {
        match ancestor.kind() {
            "singleton_class" => separator = '.',
            "class" | "module" => {
                let owner = ancestor
                    .child_by_field_name("name")
                    .map_or("", |owner| text_of(owner, text));

                return format!("{owner}{separator}{name}");
            }
            _ => {}
        }
    }

    name.to_owned()
}

/// Whether a `begin` is a try: one with no `rescue` and no `ensure` only groups
/// statements.
fn handles_errors(begin: Node<'_>) -> bool {
    children(begin).any(|c| c.is_named() && matches!(c.kind(), "rescue" | "ensure"))
}

fn has_imperative(node: Node<'_>, text: &str) -> bool {
    let mut found = false;

    walk(std::iter::once(node), |node, _| {
        found = found
            || matches!(
                Ruby.category(node, text),
                Some(
                    Category::Branch | Category::Loop | Category::Exception | Category::Assignment
                )
            );
        (!found).then_some(0)
    });
    found
}

fn operator(node: Node<'_>) -> Option<&str> {
    node.child_by_field_name("operator").map(|op| op.kind())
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

    const NAMES: &str = include_str!("../../../tests/fixtures/ruby/head/src/names.rb");
    const NOISE: &str = include_str!("../../../tests/fixtures/ruby/head/src/noise.rb");
    const CHAINS: &str = include_str!("../../../tests/fixtures/ruby/head/src/chains.rb");
    const QUIRKS: &str = include_str!("../../../tests/fixtures/ruby/head/src/quirks.rb");
    const CONTROL_FLOW: &str =
        include_str!("../../../tests/fixtures/ruby/head/src/control_flow.rb");

    #[test]
    fn methods_get_qualified_names() {
        assert_eq!(
            names("names.rb", NAMES),
            [
                "free",
                "Order#total",
                "Order#total.add",
                "Order.find",
                "Order.build",
                "Cart#total",
                "Billing.charge",
                "outer",
                "outer.helper",
            ]
        );
    }

    #[test]
    fn a_block_with_no_name_is_named_by_its_line() {
        const CALLBACKS: &str = include_str!("../../../tests/fixtures/ruby/head/src/callbacks.rb");

        // No name for the block of `it`: it is read with the block of `describe`.
        assert_eq!(
            names("callbacks.rb", CALLBACKS),
            [
                "get \"/users\"",
                "task :cleanup",
                "scope :paid",
                "before_save",
                "describe \"total\"",
                "HANDLER",
            ]
        );
    }

    #[test]
    fn control_flow_is_scored_by_depth() {
        let expected = [
            // Three branches of one list: each `if` costs 1, the call in each 2.
            ("branches", "8"),
            // `case`, then one level deeper: two calls, `unless` and its call.
            ("cases", "10"),
            ("shapes", "5"),
            // `while`, `until`, `loop` and the `while` modifier with a call
            // each, and the `break if`.
            ("loops", "14"),
            // The modifier and its `return`, the ternary and its two calls.
            ("short", "8"),
            // `begin` is 1 and what it holds is deeper: a call, `rescue` and `ensure`'s
            // call at 2, the handler's call at 3.
            ("guarded", "10"),
            // A call, `rescue` at the depth of the method, `raise` inside it.
            ("fallible", "4"),
            ("quiet", "2"),
        ];

        assert_eq!(
            functions("control_flow.rb", CONTROL_FLOW, &Config::default()),
            expected.map(|(name, score)| (name.to_owned(), score.to_owned()))
        );
    }

    #[test]
    fn side_effect_receivers_are_free() {
        let listed =
            Config::from_toml("side_effect_receivers = [\"logger\", \"Rails.logger\", \"puts\"]\n")
                .unwrap();

        // `load` calls logger.info and puts; `run` calls @logger.info,
        // self.logger.info and Rails.logger.info.
        for (function, default, without) in [("load", "4", "2"), ("Service#run", "5", "2")] {
            assert_eq!(
                score("noise.rb", NOISE, &Config::default(), function),
                default
            );
            assert_eq!(score("noise.rb", NOISE, &listed, function), without);
        }
    }

    #[test]
    fn blocks_nest_only_when_the_policy_says_so() {
        let flat = Config::from_toml("[nesting]\nhof_callbacks = false\n").unwrap();

        // select and map, and the call in the block of each one level deeper.
        assert_eq!(
            score("chains.rb", CHAINS, &Config::default(), "chained"),
            "6"
        );
        assert_eq!(score("chains.rb", CHAINS, &flat, "chained"), "4");
        // `xs.reduce(start(xs), :+)`: return, reduce and start() one level deeper.
        assert_eq!(
            score("chains.rb", CHAINS, &Config::default(), "argument"),
            "4"
        );
        assert_eq!(score("chains.rb", CHAINS, &flat, "argument"), "3");
        // `File.open` is not an iterator.
        assert_eq!(score("chains.rb", CHAINS, &Config::default(), "plain"), "2");
    }

    #[test]
    fn a_method_without_arguments_is_not_a_call() {
        let expected = [
            // Two assignments, `||`, `fallback(names)` and `reserve(count)`.
            ("accessors", "5"),
            // `if` and `raise` under it, `each`, and in its block `if` and `yield`.
            ("each_paid", "9"),
            // Only `compute(key)`.
            ("cached", "1"),
            // `unless` and the `&&` under it, `save!`, `order.ship!` and
            // `notify()`; not the two questions and not `flush`, which reads
            // as a variable.
            ("suffixes", "6"),
        ];

        assert_eq!(
            functions("quirks.rb", QUIRKS, &Config::default()),
            expected.map(|(name, score)| (name.to_owned(), score.to_owned()))
        );
    }
}
