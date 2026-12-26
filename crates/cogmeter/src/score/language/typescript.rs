//! TypeScript, TSX and JavaScript: one grammar family, the same rules.
//!
//! JavaScript is read with the TSX grammar, not with a grammar of its own: the
//! node kinds are the same, so one set of rules serves both. The price is small:
//! a comparison written like a generic call (`a < b > (c)`) is read as a call.

use std::collections::HashSet;

use tree_sitter::Node;

use super::{children, text_of, walk, Depth, Language};
use crate::config::Category;

#[derive(Debug)]
pub(crate) struct TypeScript {
    tsx: bool,
}

const TYPESCRIPT: TypeScript = TypeScript { tsx: false };
const TSX: TypeScript = TypeScript { tsx: true };

/// The adapter for `.ts`, `.tsx`, `.mts`, `.cts` and for `.js`, `.jsx`, `.mjs`,
/// `.cjs`. Case-sensitive on purpose: `A.TS` is not scored.
pub(super) fn for_path(path: &str) -> Option<&'static dyn Language> {
    let (rest, extension) = path.rsplit_once('.')?;

    // An ambient declaration (`api.d.ts`) holds types and no code to score.
    if rest.rsplit_once('.').is_some_and(|(_, inner)| inner == "d") {
        return None;
    }

    match extension {
        // A `.js` file may hold JSX, so all JavaScript takes the TSX grammar.
        "tsx" | "js" | "jsx" | "mjs" | "cjs" => Some(&TSX),
        "ts" | "mts" | "cts" => Some(&TYPESCRIPT),
        _ => None,
    }
}

/// The arguments of these methods are callbacks: `Depth::DeeperInCallbacks`.
const ARRAY_HOF_METHODS: [&str; 10] = [
    "map",
    "filter",
    "reduce",
    "reduceRight",
    "forEach",
    "flatMap",
    "find",
    "findIndex",
    "some",
    "every",
];

impl Language for TypeScript {
    fn grammar(&self) -> tree_sitter::Language {
        if self.tsx {
            tree_sitter_typescript::LANGUAGE_TSX.into()
        } else {
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
        }
    }

    fn category(&self, node: Node<'_>, _text: &str) -> Option<Category> {
        match node.kind() {
            // A `switch` is one branch, however many cases it lists.
            "if_statement" | "ternary_expression" | "switch_statement" => Some(Category::Branch),
            "for_statement" | "for_in_statement" | "while_statement" | "do_statement" => {
                Some(Category::Loop)
            }
            "try_statement" | "catch_clause" | "throw_statement" => Some(Category::Exception),
            "await_expression" | "yield_expression" => Some(Category::Suspend),
            "binary_expression" => {
                matches!(operator(node), Some("&&" | "||" | "??")).then_some(Category::Logical)
            }
            "assignment_expression" | "update_expression" => Some(Category::Assignment),
            "augmented_assignment_expression" => {
                is_counted_assignment(node).then_some(Category::Assignment)
            }
            "call_expression" => {
                // tree-sitter parses `await f<T>(x)` as `(await f)<T>(x)`.
                let suspends =
                    |n: Node<'_>| matches!(n.kind(), "await_expression" | "yield_expression");
                let awaited = node.parent().is_some_and(suspends)
                    || node.child_by_field_name("function").is_some_and(suspends);

                (is_call(node) && !awaited).then_some(Category::Call)
            }
            "return_statement" => node
                .named_children(&mut node.walk())
                .any(|c| c.kind() != "comment")
                .then_some(Category::ReturnValue),
            _ => None,
        }
    }

    /// `logger.info(...)` or `this.logger.info(...)`: an injected logger is the
    /// same noise as a global one.
    fn call_receiver<'a>(&self, call: Node<'_>, text: &'a str) -> Option<&'a str> {
        let receiver = call
            .child_by_field_name("function")
            .filter(|f| f.kind() == "member_expression")
            .and_then(|f| f.child_by_field_name("object"))?;
        let name = match receiver.kind() {
            "identifier" => receiver,
            "member_expression" => receiver
                .child_by_field_name("object")
                .filter(|o| o.kind() == "this")
                .and_then(|_| receiver.child_by_field_name("property"))?,
            _ => return None,
        };

        Some(text_of(name, text))
    }

    fn depth_of_children(&self, node: Node<'_>, text: &str) -> Depth {
        match node.kind() {
            "if_statement" | "for_statement" | "for_in_statement" | "while_statement"
            | "do_statement" | "try_statement" | "catch_clause" | "ternary_expression"
            | "switch_case" | "switch_default" => Depth::Deeper,
            // The arguments of `xs.map(...)`, not the call: its receiver stays at
            // the same depth, so `xs.filter(f).map(g)` costs no more than the same
            // two calls on separate lines.
            "arguments" => {
                let is_callback_taker = node
                    .parent()
                    .filter(|call| is_call(*call))
                    .and_then(|call| call.child_by_field_name("function"))
                    .filter(|f| f.kind() == "member_expression")
                    .and_then(|f| f.child_by_field_name("property"))
                    .is_some_and(|p| ARRAY_HOF_METHODS.contains(&text_of(p, text)));

                if is_callback_taker {
                    Depth::DeeperInCallbacks
                } else {
                    Depth::Same
                }
            }
            _ => Depth::Same,
        }
    }

    /// Declarations (overload signatures included: they take a `#n` name, so the
    /// implementation is named the same in base and head), methods, constructors,
    /// accessors, arrows and function expressions.
    fn is_function(&self, node: Node<'_>) -> bool {
        match node.kind() {
            "function_declaration"
            | "generator_function_declaration"
            | "function_signature"
            | "function_expression"
            | "generator_function"
            | "arrow_function"
            | "method_definition" => true,
            "method_signature" | "abstract_method_signature" => {
                node.parent().is_some_and(|p| p.kind() == "class_body")
            }
            _ => false,
        }
    }

    fn function_name(&self, node: Node<'_>, text: &str) -> String {
        let declares_name = matches!(
            node.kind(),
            "function_declaration"
                | "generator_function_declaration"
                | "function_signature"
                | "method_definition"
                | "method_signature"
                | "abstract_method_signature"
        );

        if declares_name {
            if let Some(name) = node.child_by_field_name("name") {
                return text_of(name, text).to_owned();
            }
        }

        borrowed_name(node, text)
    }

    /// A declaration starts at its first decorator or its `export` keyword.
    fn function_start_line(&self, node: Node<'_>) -> usize {
        let mut start = node.start_position().row;

        if node.kind() == "method_definition" {
            let mut previous = node.prev_sibling();

            while let Some(sibling) = previous {
                match sibling.kind() {
                    "decorator" => start = sibling.start_position().row,
                    "comment" => {}
                    _ => break,
                }

                previous = sibling.prev_sibling();
            }
        } else if let Some(parent) = node.parent().filter(|p| p.kind() == "export_statement") {
            start = parent.start_position().row;
        }

        start + 1
    }

    /// Top-level `const x = <expr>` initializers with no imperative code.
    fn declarative_roots(&self, root: Node<'_>, _text: &str) -> HashSet<usize> {
        children(root)
            .filter_map(|statement| match statement.kind() {
                "export_statement" => statement.child_by_field_name("declaration"),
                _ => Some(statement),
            })
            .filter(|s| matches!(s.kind(), "lexical_declaration" | "variable_declaration"))
            .flat_map(children)
            .filter(|c| c.kind() == "variable_declarator")
            .filter_map(|declarator| declarator.child_by_field_name("value"))
            .filter(|value| !has_imperative(*value))
            .map(|value| value.id())
            .collect()
    }

    fn is_else_if(&self, node: Node<'_>) -> bool {
        node.kind() == "if_statement" && node.parent().is_some_and(|p| p.kind() == "else_clause")
    }
}

/// An arrow or function expression takes the name it is assigned to.
fn borrowed_name(node: Node<'_>, text: &str) -> String {
    let Some(parent) = node.parent() else {
        return "<anon>".to_owned();
    };
    let field = match parent.kind() {
        "variable_declarator" | "public_field_definition" => "name",
        "pair" => "key",
        "parenthesized_expression" => return borrowed_name(parent, text),
        _ => return "<anon>".to_owned(),
    };

    parent
        .child_by_field_name(field)
        .map(|name| text_of(name, text))
        .filter(|name| !name.is_empty())
        .map_or_else(|| "<anon>".to_owned(), str::to_owned)
}

fn has_imperative(node: Node<'_>) -> bool {
    let mut found = false;

    walk(std::iter::once(node), |node, _| {
        found = found || is_imperative(node);
        (!found).then_some(0)
    });
    found
}

fn is_imperative(node: Node<'_>) -> bool {
    match node.kind() {
        "if_statement"
        | "for_statement"
        | "for_in_statement"
        | "while_statement"
        | "do_statement"
        | "try_statement"
        | "switch_statement"
        | "throw_statement"
        | "await_expression"
        | "yield_expression"
        | "assignment_expression"
        | "update_expression" => true,
        "augmented_assignment_expression" => is_counted_assignment(node),
        _ => false,
    }
}

fn operator(node: Node<'_>) -> Option<&str> {
    node.child_by_field_name("operator").map(|op| op.kind())
}

/// `=`, `+=`, `-=`, `*=`, `/=` count; `%=`, `??=` and the rest do not.
fn is_counted_assignment(node: Node<'_>) -> bool {
    matches!(operator(node), Some("+=" | "-=" | "*=" | "/="))
}

/// A tagged template (`` sql`...` ``) is a `call_expression` in tree-sitter, but
/// it is not a call to count or to nest under.
fn is_call(node: Node<'_>) -> bool {
    node.kind() == "call_expression"
        && node
            .child_by_field_name("arguments")
            .is_none_or(|a| a.kind() != "template_string")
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

    const NAMES: &str = include_str!("../../../tests/fixtures/typescript/head/src/names.ts");
    const NOISE: &str = include_str!("../../../tests/fixtures/typescript/head/src/noise.ts");
    const CHAINS: &str = include_str!("../../../tests/fixtures/typescript/head/src/chains.ts");

    #[test]
    fn javascript_is_read_by_the_same_rules() {
        const COMMONJS: &str =
            include_str!("../../../tests/fixtures/javascript/head/src/commonjs.cjs");
        const QUIRKS: &str = include_str!("../../../tests/fixtures/javascript/head/src/quirks.js");

        let pairs = |functions: Vec<(String, String)>| -> Vec<String> {
            functions
                .into_iter()
                .map(|(name, score)| format!("{name} {score}"))
                .collect()
        };
        let policy =
            Config::from_toml("side_effect_receivers = [\"logger\", \"console\"]\n").unwrap();

        // A function assigned to `exports` or to a prototype has no name of its
        // own: it takes the text of its line.
        assert_eq!(
            pairs(functions("commonjs.cjs", COMMONJS, &Config::default())),
            [
                "Queue 1",
                "Queue.prototype.push 4",
                "exports.read 10",
                "module.exports 6",
                "<anon> 3",
            ]
        );
        // `a < b || b > c` in `compare` is a comparison, not a generic call.
        assert_eq!(
            pairs(functions("quirks.js", QUIRKS, &policy)),
            ["noisy 2", "tagged 1", "old 15", "chained 7", "compare 2"]
        );
    }

    #[test]
    fn a_function_with_no_name_is_named_by_its_line() {
        const CALLBACKS: &str =
            include_str!("../../../tests/fixtures/typescript/head/src/callbacks.ts");

        let names: Vec<String> = functions("callbacks.ts", CALLBACKS, &Config::default())
            .into_iter()
            .map(|(name, _)| name)
            .collect();

        // Two with the same line are told apart by order.
        assert_eq!(
            names,
            [
                "app.get(\"/users\")",
                "app.get(\"/orders\")",
                "export default",
                "setTimeout",
                "setTimeout#1",
                "export const removeHook = makeRoute",
            ]
        );
    }

    #[test]
    fn functions_get_qualified_names() {
        let names: Vec<String> = functions("names.ts", NAMES, &Config::default())
            .into_iter()
            .map(|(name, _)| name)
            .collect();

        assert_eq!(
            names,
            [
                "handler",
                "method",
                "field",
                "constructor",
                "size",
                "overloaded",
                "overloaded#1",
                "overloaded#2",
                "key",
                "other",
                "\"quoted-key\"",
                "gen",
                "setTimeout",
            ]
        );
    }

    #[test]
    fn a_decorator_starts_its_method() {
        let source = Source::parse("names.ts", NAMES.to_owned()).unwrap();
        let functions = source.count_functions(&Config::default());
        let method = functions
            .iter()
            .find(|f| f.qualified_name == "method")
            .unwrap();

        // A review link to a decorated method lands on its decorator.
        assert_eq!(method.start_line, 9);
    }

    fn score(file: &str, text: &str, config: &Config, function: &str) -> String {
        let functions = functions(file, text, config);
        let (_, score) = functions.iter().find(|(name, _)| name == function).unwrap();

        score.clone()
    }

    #[test]
    fn an_else_if_is_as_deep_as_its_if() {
        const CONTROL_FLOW: &str =
            include_str!("../../../tests/fixtures/typescript/head/src/control_flow.ts");

        // `if`, `else if` and `else` are three branches of one list: each `if`
        // costs 1 and the call inside each branch costs 2. The `switch` adds 7.
        assert_eq!(
            score(
                "control_flow.ts",
                CONTROL_FLOW,
                &Config::default(),
                "branches"
            ),
            "15"
        );
    }

    #[test]
    fn side_effect_receivers_are_free() {
        let listed = Config::from_toml("side_effect_receivers = [\"logger\"]\n").unwrap();

        // `load` calls logger.info(), `run` calls this.logger.info().
        for (function, default, without) in [("load", "4", "3"), ("run", "3", "2")] {
            assert_eq!(
                score("noise.ts", NOISE, &Config::default(), function),
                default
            );
            assert_eq!(score("noise.ts", NOISE, &listed, function), without);
        }
    }

    #[test]
    fn a_closure_with_no_name_is_part_of_its_function() {
        let functions = functions("chains.ts", CHAINS, &Config::default());
        let names: Vec<&str> = functions.iter().map(|(name, _)| name.as_str()).collect();

        // No `chained.<anon>`: the callbacks of filter and map are read with it.
        assert_eq!(names, ["chained", "split", "nested", "argument"]);
        // return, filter, map, and the two calls inside the callbacks one level deeper.
        assert_eq!(
            score("chains.ts", CHAINS, &Config::default(), "chained"),
            "7"
        );
    }

    #[test]
    fn callback_arguments_nest_only_when_the_policy_says_so() {
        // `xs.reduce(add, start())`: return, reduce and start() one level deeper.
        let flat = Config::from_toml("[nesting]\nhof_callbacks = false\n").unwrap();

        assert_eq!(
            score("chains.ts", CHAINS, &Config::default(), "argument"),
            "4"
        );
        assert_eq!(score("chains.ts", CHAINS, &flat, "argument"), "3");
    }
}
