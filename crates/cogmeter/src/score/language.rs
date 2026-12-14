//! Language adapters. An adapter describes the syntax of one grammar and never
//! sees the policy: what the policy does with that syntax is decided here, once
//! for every language. Depth, weights, `#n` numbering and qualified names are
//! shared too.

mod python;
mod ruby;
mod rust;
mod typescript;

use std::{collections::HashSet, fmt};

use tree_sitter::Node;

use crate::config::{Category, Config};

/// How deep the children of a node sit, relative to the node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Depth {
    Same,
    /// An `if`, a loop, a `try` and the like.
    Deeper,
    /// The arguments of `map`, `filter` and the like: deeper only when the
    /// policy has `nesting.hof_callbacks` on.
    DeeperInCallbacks,
}

/// What the walks ask of a language. `text` is the whole source, for node text.
pub(crate) trait Language: fmt::Debug + Sync {
    fn grammar(&self) -> tree_sitter::Language;

    /// The category a node counts as, or `None` when it does not count.
    fn category(&self, node: Node<'_>, text: &str) -> Option<Category>;

    /// For a node of category `Call`: the name of the receiver when the call is
    /// a method call on a plain name (`logger` in `logger.info()`), in the form
    /// a policy lists in `side_effect_receivers`. `None` for any other call.
    fn call_receiver<'a>(&self, call: Node<'_>, text: &'a str) -> Option<&'a str>;

    /// How deep the children of `node` sit.
    fn depth_of_children(&self, node: Node<'_>, text: &str) -> Depth;

    /// Whether `node` is a function, scored on its own.
    fn is_function(&self, node: Node<'_>) -> bool;

    /// The node whose children make up the function's score. Most grammars have a
    /// `body` field; one that has not (Elixir's `do` block) overrides this.
    fn function_body<'t>(&self, function: Node<'t>) -> Option<Node<'t>> {
        function.child_by_field_name("body")
    }

    /// The function's own name, or `<anon>`. Enclosing names are added by the walk.
    fn function_name(&self, node: Node<'_>, text: &str) -> String;

    /// First line of a function, 1-based, with its decorators or attributes.
    fn function_start_line(&self, node: Node<'_>) -> usize;

    /// Ids of nodes that count once as `declarative` and are not walked into:
    /// top-level data such as a schema built with calls.
    fn declarative_roots(&self, root: Node<'_>, text: &str) -> HashSet<usize>;

    /// Whether `node` is the `if` of an `else if`. A chain of them is read as a
    /// list, top to bottom, so each one sits at the depth of the first `if`.
    fn is_else_if(&self, _node: Node<'_>) -> bool {
        false
    }

    /// Whether `node` and what is under it are left out of every score: test
    /// code that lives in the file it tests.
    fn is_skipped(&self, _node: Node<'_>, _text: &str) -> bool {
        false
    }
}

/// The adapter for a file; `None` when no language scores it. Each adapter knows
/// its own file names.
pub(crate) fn for_path(path: &str) -> Option<&'static dyn Language> {
    typescript::for_path(path)
        .or_else(|| rust::for_path(path))
        .or_else(|| ruby::for_path(path))
        .or_else(|| python::for_path(path))
}

/// The category `node` counts as under `config`: a call on a receiver that the
/// policy lists as a side effect does not count.
pub(crate) fn counted(
    language: &dyn Language,
    node: Node<'_>,
    text: &str,
    config: &Config,
) -> Option<Category> {
    let category = language.category(node, text)?;
    let is_side_effect = category == Category::Call
        && language
            .call_receiver(node, text)
            .is_some_and(|name| config.side_effect_receivers.iter().any(|r| r == name));

    (!is_side_effect).then_some(category)
}

/// The depth `node` is counted at, given the depth the walk reached it at: an
/// `else if` hangs under its `if` in the tree but is read beside it.
pub(crate) fn own_depth(language: &dyn Language, node: Node<'_>, depth: u32) -> u32 {
    depth.saturating_sub(u32::from(language.is_else_if(node)))
}

/// The depth of the children of `node`, which sits at `depth`, under `config`.
pub(crate) fn child_depth(
    language: &dyn Language,
    node: Node<'_>,
    text: &str,
    config: &Config,
    depth: u32,
) -> u32 {
    let deeper = match language.depth_of_children(node, text) {
        Depth::Same => false,
        Depth::Deeper => true,
        Depth::DeeperInCallbacks => config.nesting.hof_callbacks,
    };

    depth + u32::from(deeper)
}

pub(crate) fn text_of<'a>(node: Node<'_>, text: &'a str) -> &'a str {
    &text[node.byte_range()]
}

pub(crate) fn children(node: Node<'_>) -> impl DoubleEndedIterator<Item = Node<'_>> {
    (0..node.child_count()).filter_map(move |i| node.child(i))
}

/// Visit `roots` and what is under them in source order. `visit` gets a node and
/// its depth and returns the depth of its children, or `None` to skip them.
/// A loop with its own stack, not recursion: an expression of thousands of terms
/// (generated or minified code) is as deep as it is long.
pub(crate) fn walk<'t>(
    roots: impl DoubleEndedIterator<Item = Node<'t>>,
    mut visit: impl FnMut(Node<'t>, u32) -> Option<u32>,
) {
    let mut stack: Vec<(Node<'t>, u32)> = roots.rev().map(|root| (root, 0)).collect();

    while let Some((node, depth)) = stack.pop() {
        if let Some(child_depth) = visit(node, depth) {
            stack.extend(children(node).rev().map(|child| (child, child_depth)));
        }
    }
}
