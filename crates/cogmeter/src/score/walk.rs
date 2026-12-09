//! The two walks: a whole file (or its changed lines) with depth carried into
//! nested functions, and each function on its own with depth reset at its body.

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::{
    language::{child_depth, children, counted, walk},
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
            if !self.language.is_function(node) {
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
                if language.is_function(node) {
                    return None;
                }

                if let Some(category) = counted(language, node, text, config) {
                    total += config.score(category, depth);
                }

                Some(child_depth(language, node, text, config, depth))
            });
        }

        round2(total)
    }

    /// The names of the enclosing functions and its own, joined with dots.
    fn qualified_name(&self, node: Node<'_>) -> String {
        let mut parts = vec![self.language.function_name(node, &self.text)];
        let mut current = node.parent();

        while let Some(ancestor) = current {
            if self.language.is_function(ancestor) {
                parts.push(self.language.function_name(ancestor, &self.text));
            }
            current = ancestor.parent();
        }

        parts.reverse();
        parts.join(".")
    }
}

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
            let end = node.end_position().row + 1;

            if self
                .included
                .is_none_or(|lines| (start..=end).any(|line| lines.contains(&line)))
            {
                self.add(Category::Declarative, depth, "builder-chain", start);
            }

            return None;
        }

        let (language, text) = (self.source.language, self.source.text.as_str());

        if let Some(category) = counted(language, node, text, self.config) {
            if self.included.is_none_or(|lines| lines.contains(&start)) {
                self.add(category, depth, node.kind(), start);
            }
        }

        Some(child_depth(language, node, text, self.config, depth))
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
