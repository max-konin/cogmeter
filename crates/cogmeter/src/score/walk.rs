//! The two walks: a whole file (or its changed lines) with depth carried into
//! nested functions, and each function on its own with depth reset at its body.

use std::{
    collections::{HashMap, HashSet},
    ops::RangeInclusive,
};

use tree_sitter::Node;

use super::{
    language::{child_depth, children, counted, own_depth, walk},
    round2, Contributor, FileResult, FunctionInfo, Source,
};
use crate::config::{Category, Config};

impl Source {
    /// Score the whole file, or only the nodes that start on `included` lines.
    /// Depth does not reset inside functions here.
    pub fn count_file(&self, config: &Config, included: Option<&HashSet<usize>>) -> FileResult {
        let mut file = FileWalk {
            source: self,
            config,
            included,
            roots: self
                .language
                .declarative_roots(self.tree.root_node(), &self.text),
            ops: 0.0,
            nested_ops: 0.0,
            contributors: Vec::new(),
        };

        walk(children(self.tree.root_node()), |node, depth| {
            file.visit(node, depth)
        });

        let FileWalk {
            ops,
            nested_ops,
            mut contributors,
            ..
        } = file;

        contributors.sort_by(|a, b| b.weight.total_cmp(&a.weight));
        contributors.truncate(5);
        FileResult {
            ops: round2(ops),
            nested_ops: round2(nested_ops),
            top_contributors: contributors,
        }
    }

    /// Score every function on its own: depth resets at its body and nested
    /// functions are left to their own entry. Scores are for deltas, not
    /// comparable with `count_file`.
    pub fn count_functions(&self, config: &Config) -> Vec<FunctionInfo> {
        let mut out = Vec::new();
        let mut seen = HashMap::<String, usize>::new();

        self.each_node(|node| {
            if !self.is_unit(node) || self.is_skipped(node) {
                return;
            }

            let qualified = self.qualified_name(node);
            let count = seen.entry(qualified.clone()).or_insert(0);
            let name = if *count == 0 {
                qualified
            } else {
                format!("{qualified}#{count}")
            };

            *count += 1;
            out.push(FunctionInfo {
                qualified_name: name,
                start_line: self.language.function_start_line(node),
                end_line: node.end_position().row + 1,
                nested_ops: self.score_body(node, config),
            });
        });
        out
    }

    fn score_body(&self, function: Node<'_>, config: &Config) -> f64 {
        let (language, text) = (self.language, self.text.as_str());
        let mut total = 0.0;

        // The body's children are visited, not the body itself, so a concise
        // arrow body (`x => f(x)`) does not count its top node.
        if let Some(body) = language.function_body(function) {
            walk(children(body), |node, depth| {
                if self.is_unit(node) {
                    return None;
                }

                let depth = own_depth(language, node, depth);

                if let Some(category) = counted(language, node, text, config) {
                    total += config.score(category, depth);
                }

                Some(child_depth(language, node, text, config, depth))
            });
        }

        round2(total)
    }

    /// Whether `node` is a function scored on its own. A closure with no name
    /// inside a function is not: it is a part of that function, read with it.
    /// At the top of a file it has no function to belong to, so it stands alone.
    fn is_unit(&self, node: Node<'_>) -> bool {
        let language = self.language;

        if !language.is_function(node) {
            return false;
        }

        let is_inside_a_function =
            std::iter::successors(node.parent(), Node::parent).any(|n| language.is_function(n));

        !is_inside_a_function || language.function_name(node, &self.text) != "<anon>"
    }

    /// Whether `node` sits in code the language leaves out, such as inline tests.
    fn is_skipped(&self, node: Node<'_>) -> bool {
        std::iter::successors(Some(node), Node::parent)
            .any(|n| self.language.is_skipped(n, &self.text))
    }

    /// The names of the enclosing functions and its own, joined with dots.
    fn qualified_name(&self, node: Node<'_>) -> String {
        let mut parts = vec![self.unit_name(node)];
        let mut current = node.parent();

        while let Some(ancestor) = current {
            if self.is_unit(ancestor) {
                parts.push(self.unit_name(ancestor));
            }
            current = ancestor.parent();
        }

        parts.reverse();
        parts.join(".")
    }
}

impl Source {
    /// The name of a function scored on its own. One with no name is named by
    /// the code it is written in: the text of its line before it, such as
    /// `it("works")` or `app.get("/users")`; when it starts a line, the first
    /// line of its statement. Numbered by order instead, each would get a new
    /// name when one is added above it, and a false delta.
    fn unit_name(&self, node: Node<'_>) -> String {
        let name = self.language.function_name(node, &self.text);

        if name != "<anon>" {
            return name;
        }

        let before = self.text.get(..node.start_byte()).unwrap_or_default();
        let statement = std::iter::successors(Some(node), Node::parent)
            .take_while(|n| n.parent().is_some())
            .last()
            .and_then(|top| before.get(top.start_byte()..));
        let lines = [
            before.rsplit('\n').next(),
            statement.and_then(|s| s.lines().next()),
        ];

        lines
            .into_iter()
            .flatten()
            .map(label)
            .find(|label| !label.is_empty())
            .unwrap_or(name)
    }
}

/// A line of code as a name: without the `(`, `,` or `=` it ends with.
fn label(line: &str) -> String {
    let mut label: String = line
        .trim_start()
        .trim_end_matches(|c: char| c.is_whitespace() || "(,=:".contains(c))
        .chars()
        .take(MAX_LABEL)
        .collect();

    if label.matches('(').count() > label.matches(')').count() {
        label.push(')');
    }

    label
}

/// The longest name taken from the code around a function with no name.
const MAX_LABEL: usize = 60;

struct FileWalk<'a> {
    source: &'a Source,
    config: &'a Config,
    included: Option<&'a HashSet<usize>>,
    roots: HashSet<usize>,
    ops: f64,
    nested_ops: f64,
    contributors: Vec<Contributor>,
}

impl FileWalk<'_> {
    /// Count `node`; the depth of its children, or `None` when it is counted whole.
    fn visit(&mut self, node: Node<'_>, depth: u32) -> Option<u32> {
        let start = node.start_position().row + 1;

        if self.roots.contains(&node.id()) {
            if self.is_included(start..=node.end_position().row + 1) {
                self.add(Category::Declarative, depth, "builder-chain", start);
            }

            return None;
        }

        let (language, text) = (self.source.language, self.source.text.as_str());

        if language.is_skipped(node, text) {
            return None;
        }

        let depth = own_depth(language, node, depth);

        if let Some(category) = counted(language, node, text, self.config) {
            if self.is_included(start..=start) {
                self.add(category, depth, node.kind(), start);
            }
        }

        Some(child_depth(language, node, text, self.config, depth))
    }

    /// Whether one of `lines` is among the lines the walk is limited to.
    fn is_included(&self, mut lines: RangeInclusive<usize>) -> bool {
        self.included
            .is_none_or(|included| lines.any(|line| included.contains(&line)))
    }

    fn add(&mut self, category: Category, depth: u32, kind: &str, line: usize) {
        let weight = self.config.weights.of(category);

        if weight == 0.0 {
            return;
        }

        let contribution = self.config.score(category, depth);

        self.ops += weight;
        self.nested_ops += contribution;
        self.contributors.push(Contributor {
            kind: kind.to_owned(),
            line,
            weight: round2(contribution),
        });
    }
}
