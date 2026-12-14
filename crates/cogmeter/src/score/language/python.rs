//! Python.

use std::collections::HashSet;

use tree_sitter::Node;

use super::{children, text_of, walk, Depth, Language};
use crate::config::Category;

#[derive(Debug)]
pub(crate) struct Python;

/// The adapter for `.py`. A stub (`.pyi`) holds types and no code to score.
pub(super) fn for_path(path: &str) -> Option<&'static dyn Language> {
    let (_, extension) = path.rsplit_once('.')?;

    (extension == "py").then_some(&Python)
}

/// The arguments of these functions are callbacks: `Depth::DeeperInCallbacks`.
const CALLBACK_TAKERS: [&str; 3] = ["map", "filter", "reduce"];

impl Language for Python {
    fn grammar(&self) -> tree_sitter::Language {
        tree_sitter_python::LANGUAGE.into()
    }

    fn category(&self, node: Node<'_>, _text: &str) -> Option<Category> {
        // The keyword `await` has the same kind as the node it opens.
        if !node.is_named() {
            return None;
        }

        match node.kind() {
            // A `match` is one branch, however many cases it lists.
            "if_statement" | "elif_clause" | "conditional_expression" | "match_statement" => {
                Some(Category::Branch)
            }
            // The `if` of a comprehension; the guard of a `case` is free.
            "if_clause" => node
                .parent()
                .is_some_and(is_comprehension)
                .then_some(Category::Branch),
            "for_statement" | "while_statement" => Some(Category::Loop),
            // One loop, however many `for` it has: it is the `map` of Python.
            _ if is_comprehension(node) => Some(Category::Loop),
            "try_statement" | "except_clause" | "raise_statement" => Some(Category::Exception),
            "await" | "yield" => Some(Category::Suspend),
            "boolean_operator" => Some(Category::Logical),
            // `count: int` declares and assigns nothing.
            "assignment" => node
                .child_by_field_name("right")
                .map(|_| Category::Assignment),
            "named_expression" => Some(Category::Assignment),
            // `%=`, `|=` and the rest do not count.
            "augmented_assignment" => {
                let operator = node.child_by_field_name("operator").map(|op| op.kind());

                matches!(operator, Some("+=" | "-=" | "*=" | "/=")).then_some(Category::Assignment)
            }
            // `await f()` is only the await and `raise Error(x)` only the raise.
            "call" => node
                .parent()
                .is_none_or(|p| !matches!(p.kind(), "await" | "raise_statement"))
                .then_some(Category::Call),
            "return_statement" => node
                .named_children(&mut node.walk())
                .any(|c| c.kind() != "comment")
                .then_some(Category::ReturnValue),
            _ => None,
        }
    }

    /// `logger.info(...)` and `self.logger.info(...)` are `logger`; a plain
    /// function is its own name (`print`).
    fn call_receiver<'a>(&self, call: Node<'_>, text: &'a str) -> Option<&'a str> {
        let function = call.child_by_field_name("function")?;
        let name = match function.kind() {
            "identifier" => function,
            "attribute" => {
                let object = function.child_by_field_name("object")?;

                match object.kind() {
                    "identifier" => object,
                    "attribute" => object
                        .child_by_field_name("object")
                        .filter(|owner| text_of(*owner, text) == "self")
                        .and_then(|_| object.child_by_field_name("attribute"))?,
                    _ => return None,
                }
            }
            _ => return None,
        };

        Some(text_of(name, text))
    }

    fn depth_of_children(&self, node: Node<'_>, text: &str) -> Depth {
        match node.kind() {
            "if_statement"
            | "elif_clause"
            | "conditional_expression"
            | "case_clause"
            | "for_statement"
            | "while_statement"
            | "try_statement"
            | "except_clause" => Depth::Deeper,
            _ if is_comprehension(node) => Depth::DeeperInCallbacks,
            // The arguments of `map(f, xs)` and `functools.reduce(f, xs)`.
            "argument_list" => {
                let takes_callback = node
                    .parent()
                    .and_then(|call| call.child_by_field_name("function"))
                    .map(|f| f.child_by_field_name("attribute").unwrap_or(f))
                    .is_some_and(|name| CALLBACK_TAKERS.contains(&text_of(name, text)));

                if takes_callback {
                    Depth::DeeperInCallbacks
                } else {
                    Depth::Same
                }
            }
            _ => Depth::Same,
        }
    }

    fn is_function(&self, node: Node<'_>) -> bool {
        node.is_named() && matches!(node.kind(), "function_definition" | "lambda")
    }

    /// A method is named with its class, `Order.total`: two classes of one file
    /// often have a method of the same name. A lambda takes the name it is
    /// assigned to.
    fn function_name(&self, node: Node<'_>, text: &str) -> String {
        if node.kind() == "lambda" {
            return node
                .parent()
                .filter(|p| p.kind() == "assignment")
                .and_then(|a| a.child_by_field_name("left"))
                .filter(|left| left.kind() == "identifier")
                .map_or_else(
                    || "<anon>".to_owned(),
                    |left| text_of(left, text).to_owned(),
                );
        }

        let name = node
            .child_by_field_name("name")
            .map_or("<anon>", |name| text_of(name, text));
        let class = with_decorators(node)
            .parent()
            .filter(|body| body.kind() == "block")
            .and_then(|body| body.parent())
            .filter(|class| class.kind() == "class_definition")
            .and_then(|class| class.child_by_field_name("name"));

        match class {
            Some(class) => format!("{}.{name}", text_of(class, text)),
            None => name.to_owned(),
        }
    }

    /// A function starts at its first decorator.
    fn function_start_line(&self, node: Node<'_>) -> usize {
        with_decorators(node).start_position().row + 1
    }

    /// Assignments with no imperative code, at the top of a module or in the
    /// body of a class, where the fields of a model are. The whole assignment
    /// is the root, so its `=` is not counted on top.
    fn declarative_roots(&self, root: Node<'_>, text: &str) -> HashSet<usize> {
        let mut roots = HashSet::new();

        walk(children(root), |node, _| match node.kind() {
            "class_definition" | "decorated_definition" | "block" | "expression_statement" => {
                Some(0)
            }
            "assignment" => {
                let value = node.child_by_field_name("right");

                if value.is_some_and(|value| !has_imperative(value, text)) {
                    roots.insert(node.id());
                }

                None
            }
            _ => None,
        });

        roots
    }

    fn is_else_if(&self, node: Node<'_>) -> bool {
        node.kind() == "elif_clause"
    }
}

/// `[f(x) for x in xs]` and its set, dict and generator forms.
fn is_comprehension(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "list_comprehension"
            | "set_comprehension"
            | "dictionary_comprehension"
            | "generator_expression"
    )
}

/// The node that holds the decorators of `function`, or the function itself.
fn with_decorators(function: Node<'_>) -> Node<'_> {
    function
        .parent()
        .filter(|p| p.kind() == "decorated_definition")
        .unwrap_or(function)
}

fn has_imperative(node: Node<'_>, text: &str) -> bool {
    let mut found = false;

    walk(std::iter::once(node), |node, _| {
        found = found
            || matches!(
                Python.category(node, text),
                Some(
                    Category::Branch
                        | Category::Loop
                        | Category::Exception
                        | Category::Suspend
                        | Category::Assignment
                )
            );
        (!found).then_some(0)
    });
    found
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

    fn owned<const N: usize>(pairs: [(&str, &str); N]) -> [(String, String); N] {
        pairs.map(|(name, score)| (name.to_owned(), score.to_owned()))
    }

    const NAMES: &str = include_str!("../../../tests/fixtures/python/head/src/names.py");
    const NOISE: &str = include_str!("../../../tests/fixtures/python/head/src/noise.py");
    const CHAINS: &str = include_str!("../../../tests/fixtures/python/head/src/chains.py");
    const QUIRKS: &str = include_str!("../../../tests/fixtures/python/head/src/quirks.py");
    const CONTROL_FLOW: &str =
        include_str!("../../../tests/fixtures/python/head/src/control_flow.py");

    #[test]
    fn functions_get_qualified_names() {
        assert_eq!(
            names("names.py", NAMES),
            [
                "free",
                "Order.total",
                "Order.total.add",
                "Order.find",
                "Meta.label",
                "Cart.total",
                "outer",
                "outer.inner",
            ]
        );
    }

    #[test]
    fn a_decorator_starts_its_function() {
        let source = Source::parse("names.py", NAMES.to_owned()).unwrap();
        let functions = source.count_functions(&Config::default());
        let method = functions
            .iter()
            .find(|f| f.qualified_name == "Order.total")
            .unwrap();

        // A review link to a decorated method lands on its first decorator.
        assert_eq!(method.start_line, 10);
    }

    #[test]
    fn a_lambda_with_no_name_is_named_by_its_line() {
        const CALLBACKS: &str =
            include_str!("../../../tests/fixtures/python/head/src/callbacks.py");

        assert_eq!(
            names("callbacks.py", CALLBACKS),
            [
                "app.add_url_rule(\"/users\", view_func)",
                "signal.connect",
                "on_error",
            ]
        );
    }

    #[test]
    fn control_flow_is_scored_by_depth() {
        assert_eq!(
            functions("control_flow.py", CONTROL_FLOW, &Config::default()),
            owned([
                // Three branches of one list: each `if` costs 1, the call in each 2.
                ("branches", "8"),
                // `match`, then one level deeper: two calls and an `if`, with
                // its two calls one level deeper again. The guard is free.
                ("cases", "13"),
                // `while` and `for` with two calls each: the `else` of a loop
                // is as deep as its body.
                ("loops", "10"),
                // `if`, under it `return` and the conditional expression, and
                // its two calls; then `return 0`.
                ("short", "12"),
                // `try` is 1 and what it holds is deeper: a call, `except` and
                // the call of `finally` at 2, the handler's call at 3. `raise`
                // is 1 and the exception it builds is free.
                ("guarded", "11"),
                // Three calls and a `return`: `with` nests nothing.
                ("managed", "3"),
            ])
        );
    }

    #[test]
    fn side_effect_receivers_are_free() {
        let listed =
            Config::from_toml("side_effect_receivers = [\"logger\", \"print\"]\n").unwrap();
        let score = |config: &Config, function: &str| {
            let functions = functions("noise.py", NOISE, config);
            let (_, score) = functions.iter().find(|(name, _)| name == function).unwrap();

            score.clone()
        };

        // `load` calls logger.info and print; `run` calls self.logger.info
        // and logger.info.
        for function in ["load", "Service.run"] {
            assert_eq!(score(&Config::default(), function), "4");
            assert_eq!(score(&listed, function), "2");
        }
    }

    #[test]
    fn comprehensions_nest_only_when_the_policy_says_so() {
        let flat = Config::from_toml("[nesting]\nhof_callbacks = false\n").unwrap();

        assert_eq!(
            functions("chains.py", CHAINS, &Config::default()),
            owned([
                // `return`, the comprehension, and `convert(x)` one level deeper.
                ("mapped", "4"),
                // The same, with `if` and `keep(x)` one level deeper too.
                ("filtered", "8"),
                // The inner comprehension at 2, its `if` and call at 3.
                ("nested", "10"),
                // `return`, `sum` and the generator.
                ("total", "3"),
                // `return`, `list`, `map`, and `filter` one level deeper.
                ("argument", "5"),
            ])
        );
        assert_eq!(
            functions("chains.py", CHAINS, &flat),
            owned([
                ("mapped", "3"),
                ("filtered", "5"),
                ("nested", "5"),
                ("total", "3"),
                ("argument", "4"),
            ])
        );
    }

    #[test]
    fn awaited_and_raised_calls_are_not_counted_twice() {
        assert_eq!(
            functions("quirks.py", QUIRKS, &Config::default()),
            owned([
                // An assignment and its call, `if` and `raise` under it,
                // `return` and `await`.
                ("typed", "7"),
                // `while`, under it `:=`, its call, an assignment and its
                // call; `return`. Not the annotation.
                ("walrus", "10"),
                // `for`, `if` and `yield`, each one level deeper.
                ("paid", "6"),
            ])
        );
    }
}
