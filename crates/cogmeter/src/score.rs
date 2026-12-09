//! Scoring with tree-sitter. A `language` adapter decides which syntax nodes
//! count, nest or are functions; `walk` turns that into scores.

mod language;
mod walk;

use tree_sitter::{Node, Parser, Tree};

use language::Language;

/// A parsed source file and the language it is scored as.
#[derive(Debug)]
pub struct Source {
    text: String,
    tree: Tree,
    language: &'static dyn Language,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Contributor {
    pub kind: String,
    pub line: usize,
    pub weight: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FileResult {
    pub ops: f64,
    pub nested_ops: f64,
    /// The five heaviest counted nodes.
    pub top_contributors: Vec<Contributor>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionInfo {
    /// Names of the enclosing functions joined with dots: `outer.inner`. A closure with no name is part
    /// of the function around it; one at the top of a file is `<anon>`, `<anon>#1`.
    pub qualified_name: String,
    pub start_line: usize,
    pub end_line: usize,
    pub nested_ops: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Readability {
    /// Score of the heaviest function.
    pub peak: f64,
}

/// Two decimals, halves rounded up (`-0.125` → `-0.12`), so sums of fractional
/// weights print without float noise.
pub fn round2(n: f64) -> f64 {
    (n * 100.0 + 0.5).floor() / 100.0
}

impl Source {
    /// Parse `text` in the language its `path` extension names.
    pub fn parse(path: &str, text: String) -> Result<Self, String> {
        let language =
            language::for_path(path).ok_or_else(|| format!("{path}: no language for this file"))?;
        let mut parser = Parser::new();
        parser
            .set_language(&language.grammar())
            .map_err(|error| format!("{path}: {error}"))?;

        let tree = parser
            .parse(&text, None)
            .ok_or_else(|| format!("{path}: parser gave no tree"))?;

        Ok(Self {
            text,
            tree,
            language,
        })
    }

    /// Whether the parser met syntax it does not know: broken code, or a
    /// construct newer than the grammar. Such a file is scored on what parsed.
    pub fn has_parse_errors(&self) -> bool {
        self.tree.root_node().has_error()
    }

    pub(crate) fn each_node(&self, mut f: impl FnMut(Node<'_>)) {
        let mut cursor = self.tree.walk();

        loop {
            f(cursor.node());

            if cursor.goto_first_child() {
                continue;
            }

            loop {
                if cursor.goto_next_sibling() {
                    break;
                }

                if !cursor.goto_parent() {
                    return;
                }
            }
        }
    }
}

/// Whether some language adapter scores this file.
pub(crate) fn is_supported(path: &str) -> bool {
    language::for_path(path).is_some()
}

/// The heaviest function among those that score; `None` when none does.
pub fn readability(functions: &[FunctionInfo]) -> Option<Readability> {
    functions
        .iter()
        .map(|f| f.nested_ops)
        .filter(|score| *score > 0.0)
        .reduce(f64::max)
        .map(|peak| Readability { peak })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn round2_rounds_halves_up() {
        assert_eq!(round2(-0.004).to_string(), "0");
        assert_eq!(round2(0.125).to_string(), "0.13");
    }

    #[test]
    fn a_very_deep_expression_is_scored() {
        // `a + a + …` nests one level per term: generated and minified code does this.
        let text = format!(
            "function f() {{ return {}; }}\n",
            vec!["a"; 100_000].join(" + ")
        );
        let source = Source::parse("deep.ts", text).unwrap();
        let config = Config::default();

        assert_eq!(source.count_functions(&config).len(), 1);
        assert_eq!(source.count_file(&config, None).nested_ops.to_string(), "1");
    }
}
