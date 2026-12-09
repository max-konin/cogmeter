//! One changed file: the score of its changed lines, and the delta of each
//! function it touches between the merge base and head.

use std::collections::HashSet;

use super::{
    diff::Diff,
    git::{git, parse_changed_lines, Change, ChangedLines},
};
use crate::{
    config::{file_stem, RiskRule},
    score::{readability, round2, FunctionInfo, Readability, Source},
};

#[derive(Debug, Clone)]
pub(crate) struct TouchedFn {
    pub(crate) name: String,
    pub(crate) delta: f64,
    pub(crate) head_nested: f64,
    pub(crate) head_start: Option<usize>,
    pub(crate) anchor_line: Option<usize>,
}

impl TouchedFn {
    pub(crate) fn link_line(&self) -> Option<usize> {
        self.anchor_line.or(self.head_start)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct FileScore {
    pub(crate) path: String,
    pub(crate) status: char,
    pub(crate) diff_nested: f64,
    pub(crate) impact: f64,
    pub(crate) added: usize,
    pub(crate) deleted: usize,
    pub(crate) risk_tags: Vec<RiskRule>,
    pub(crate) no_direct_spec: bool,
    pub(crate) touched: Vec<TouchedFn>,
    pub(crate) priority: f64,
    pub(crate) anchor_line: Option<usize>,
    pub(crate) old_readability: Option<Readability>,
    pub(crate) new_readability: Option<Readability>,
    /// The head version did not parse cleanly, so its scores may be off.
    pub(crate) parse_errors: bool,
}

impl FileScore {
    pub(crate) fn tags(&self) -> Vec<&str> {
        self.risk_tags.iter().map(|t| t.tag.as_str()).collect()
    }
}

/// A file with no test in the diff is flagged from this impact up.
const UNTESTED_IMPACT: f64 = 20.0;
/// What the flag adds to the review priority of the file.
const UNTESTED_BONUS: f64 = 25.0;
/// A file that adds this much impact gets `HEAVY_BONUS` on top.
pub(crate) const HEAVY_IMPACT: f64 = 80.0;
const HEAVY_BONUS: f64 = 20.0;

impl Diff<'_> {
    pub(crate) fn score_file(
        &self,
        change: &Change,
        spec_bases: &HashSet<String>,
    ) -> Result<FileScore, String> {
        let new_source = Source::parse(&change.path, self.show(&self.options.head, &change.path)?)?;
        let lines = self.changed_lines(change)?;

        // The score of the changed lines; a new file is scored whole.
        let included = (!change.is_added()).then_some(&lines.added);
        let diff_nested = new_source.count_file(self.config, included).nested_ops;

        // Per touched function, head score minus base score.
        let new_fns = new_source.count_functions(self.config);
        let old_fns = self.base_functions(change);
        let (impact, touched) = function_impact(change.is_added(), &new_fns, &old_fns, &lines);

        let risk_tags: Vec<RiskRule> = self
            .config
            .risk_tags(&change.path)
            .into_iter()
            .cloned()
            .collect();
        let has_spec = file_stem(&change.path).is_some_and(|s| spec_bases.contains(s));
        let no_direct_spec = !has_spec && impact >= UNTESTED_IMPACT;

        Ok(FileScore {
            path: change.path.clone(),
            status: change.status,
            diff_nested,
            impact,
            added: lines.added.len(),
            deleted: lines.removed.len(),
            priority: priority(diff_nested, impact, &risk_tags, no_direct_spec),
            risk_tags,
            no_direct_spec,
            touched,
            anchor_line: lines.added.iter().min().copied(),
            old_readability: readability(&old_fns),
            new_readability: readability(&new_fns),
            parse_errors: new_source.has_parse_errors(),
        })
    }

    /// The lines of the file that the diff adds and removes.
    fn changed_lines(&self, change: &Change) -> Result<ChangedLines, String> {
        let diff = match &change.old_path {
            // Against the old path, so a moved file counts only its edits.
            Some(old) => git(
                self.root,
                &[
                    "diff",
                    "--no-ext-diff",
                    "--unified=0",
                    &format!("{}:{old}", self.merge_base),
                    &format!("{}:{}", self.options.head, change.path),
                ],
            )?,
            None => git(
                self.root,
                &[
                    "diff",
                    "--no-ext-diff",
                    "--unified=0",
                    &self.range,
                    "--",
                    &change.path,
                ],
            )?,
        };

        Ok(parse_changed_lines(&diff))
    }

    /// The functions of the file at the merge base; none for an added file, or
    /// for one that is missing there.
    fn base_functions(&self, change: &Change) -> Vec<FunctionInfo> {
        if change.is_added() {
            return Vec::new();
        }

        let path = change.old_path.as_deref().unwrap_or(&change.path);

        self.show(&self.merge_base, path)
            .and_then(|text| Source::parse(path, text))
            .map(|source| source.count_functions(self.config))
            .unwrap_or_default()
    }
}

/// Where a file stands in the review order: the larger of its two scores, raised
/// by its risk tags, plus what the flags add.
fn priority(diff_nested: f64, impact: f64, risk_tags: &[RiskRule], no_direct_spec: bool) -> f64 {
    let risk = 1.0 + risk_tags.iter().fold(0.0, |sum, tag| sum + tag.weight);
    let untested = if no_direct_spec { UNTESTED_BONUS } else { 0.0 };
    let heavy = if impact >= HEAVY_IMPACT {
        HEAVY_BONUS
    } else {
        0.0
    };

    (diff_nested.max(impact.abs()) * risk + untested + heavy + 0.5).floor()
}

/// The impact of a file and its touched functions, heaviest delta first.
fn function_impact(
    is_new_file: bool,
    new_fns: &[FunctionInfo],
    old_fns: &[FunctionInfo],
    lines: &ChangedLines,
) -> (f64, Vec<TouchedFn>) {
    let mut touched = changed_functions(is_new_file, new_fns, old_fns, lines);
    touched.extend(removed_functions(new_fns, old_fns));

    let impact = touched.iter().fold(0.0, |sum, t| sum + t.delta);

    touched.sort_by(|a, b| b.delta.abs().total_cmp(&a.delta.abs()));

    (round2(impact), touched)
}

/// The functions of head whose score moved. In an added file every function is
/// new. Otherwise a function counts when a changed line falls inside it, or when
/// its old version lost a line: an edit that only deletes still changes the score.
fn changed_functions(
    is_new_file: bool,
    new_fns: &[FunctionInfo],
    old_fns: &[FunctionInfo],
    lines: &ChangedLines,
) -> Vec<TouchedFn> {
    let first_in = |lines: &HashSet<usize>, f: &FunctionInfo| {
        (f.start_line..=f.end_line).find(|l| lines.contains(l))
    };
    let touched = |f: &FunctionInfo| {
        let anchor = first_in(&lines.added, f);
        let old = old_fns
            .iter()
            .find(|o| o.qualified_name == f.qualified_name)
            .filter(|_| !is_new_file);
        let lost_a_line = old.is_some_and(|o| first_in(&lines.removed, o).is_some());

        if !is_new_file && anchor.is_none() && !lost_a_line {
            return None;
        }

        Some(TouchedFn {
            name: f.qualified_name.clone(),
            delta: round2(f.nested_ops - old.map_or(0.0, |o| o.nested_ops)),
            head_nested: f.nested_ops,
            head_start: Some(f.start_line),
            // A new file links to the function; an edit, to its first changed line.
            anchor_line: anchor.or(is_new_file.then_some(f.start_line)),
        })
    };

    new_fns
        .iter()
        .filter_map(touched)
        .filter(|t| t.delta != 0.0)
        .collect()
}

/// A function gone from head counts negative.
fn removed_functions<'a>(
    new_fns: &'a [FunctionInfo],
    old_fns: &'a [FunctionInfo],
) -> impl Iterator<Item = TouchedFn> + 'a {
    old_fns
        .iter()
        .filter(|o| o.nested_ops > 0.0)
        .filter(|o| !new_fns.iter().any(|f| f.qualified_name == o.qualified_name))
        .map(|old| TouchedFn {
            name: old.qualified_name.clone(),
            delta: -old.nested_ops,
            head_nested: 0.0,
            head_start: None,
            anchor_line: None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::format::num;

    fn function(name: &str, lines: (usize, usize), score: f64) -> FunctionInfo {
        FunctionInfo {
            qualified_name: name.to_owned(),
            start_line: lines.0,
            end_line: lines.1,
            nested_ops: score,
        }
    }

    fn deltas(touched: &[TouchedFn]) -> Vec<(&str, f64)> {
        touched.iter().map(|t| (t.name.as_str(), t.delta)).collect()
    }

    #[test]
    fn an_edit_that_only_deletes_lines_counts() {
        // `f` lost its lines 3-4 and added nothing; `g` only moved up.
        let old = [function("f", (1, 6), 5.0), function("g", (8, 10), 2.0)];
        let new = [function("f", (1, 4), 2.0), function("g", (6, 8), 2.0)];
        let lines = ChangedLines {
            removed: HashSet::from([3, 4]),
            added: HashSet::new(),
        };
        let (impact, touched) = function_impact(false, &new, &old, &lines);

        assert_eq!(deltas(&touched), [("f", -3.0)]);
        assert_eq!(touched[0].link_line(), Some(1));
        assert_eq!(num(impact), "-3");
    }

    #[test]
    fn changed_new_and_deleted_functions() {
        let old = [function("kept", (1, 3), 4.0), function("gone", (5, 9), 6.0)];
        let new = [
            function("kept", (1, 5), 7.0),
            function("added", (7, 9), 2.0),
        ];
        let lines = ChangedLines {
            removed: HashSet::from([5, 6, 7, 8, 9]),
            added: HashSet::from([3, 4, 7, 8, 9]),
        };
        let (impact, touched) = function_impact(false, &new, &old, &lines);

        assert_eq!(
            deltas(&touched),
            [("gone", -6.0), ("kept", 3.0), ("added", 2.0)]
        );
        assert_eq!(touched[1].link_line(), Some(3));
        assert_eq!(num(impact), "-1");
    }

    #[test]
    fn every_function_of_a_new_file_counts() {
        let new = [function("a", (1, 3), 4.0), function("b", (5, 6), 0.0)];
        let lines = ChangedLines {
            removed: HashSet::new(),
            added: (1..=6).collect(),
        };
        let (impact, touched) = function_impact(true, &new, &[], &lines);

        assert_eq!(deltas(&touched), [("a", 4.0)]);
        assert_eq!(num(impact), "4");
    }
}
