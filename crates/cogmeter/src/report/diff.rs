//! The diff report: per changed file, the score of the changed lines and the
//! delta of each touched function, then review priorities.

use std::{
    collections::HashMap,
    fmt::Write as _,
    path::{Path, PathBuf},
};

use serde_json::Value;

use super::{
    file::FileScore,
    format::encode_uri,
    git::{blobs, git, parse_changes, Change},
    markdown, parallel, signals,
};
use crate::{
    config::{Config, Verdict},
    score::{is_supported, round2},
};

/// What to compare and where links point.
#[derive(Debug, Clone, Default)]
pub struct DiffOptions {
    pub base: String,
    pub head: String,
    pub repo_root: PathBuf,
    pub include_tests: bool,
    /// PR number, only echoed into the signals.
    pub pr: Option<String>,
    /// `owner/name`; with `head_sha` it turns on blob links.
    pub repo: Option<String>,
    pub head_sha: Option<String>,
}

/// A rendered diff report: markdown for people, `signals` for agents.
#[derive(Debug, Clone)]
pub struct DiffReport {
    pub markdown: String,
    pub signals: Value,
}

/// Everything the diff loop needs besides the file itself.
pub(crate) struct Diff<'a> {
    pub(crate) options: &'a DiffOptions,
    pub(crate) config: &'a Config,
    pub(crate) root: &'a Path,
    pub(crate) merge_base: String,
    /// The content of the scored files at the merge base and at head, by blob id.
    pub(crate) blobs: HashMap<String, String>,
    pub(crate) range: String,
}

impl Diff<'_> {
    pub(crate) fn blob_link(&self, path: &str, line: Option<usize>) -> Value {
        let (Some(slug), Some(sha)) = (&self.options.repo, &self.options.head_sha) else {
            return Value::Null;
        };
        let mut url = format!("https://github.com/{slug}/blob/{sha}/{}", encode_uri(path));

        if let Some(line) = line {
            let _ = write!(url, "#L{line}");
        }

        Value::String(url)
    }
}

/// Score what `head` adds on top of its merge base with `base`.
pub fn diff(options: &DiffOptions, config: &Config) -> Result<DiffReport, String> {
    let root = options.repo_root.as_path();
    let range = format!("{}...{}", options.base, options.head);
    // The changed files, their blobs and their changed lines, all from one call:
    // a git call per file is what a large diff would wait for.
    let output = git(
        root,
        &[
            "diff",
            "--no-ext-diff",
            "--raw",
            "-z",
            "-M",
            "--no-abbrev",
            "--patch",
            "--unified=0",
            &range,
        ],
    )
    .map_err(|error| {
        format!(
            "{error}\nhint: make sure '{}' exists locally (try `git fetch origin`)",
            options.base
        )
    })?;
    // Base-side content comes from the merge base, the same commit the three-dot diff uses.
    let merge_base = git(root, &["merge-base", &options.base, &options.head])?
        .trim()
        .to_owned();
    let changes = parse_changes(&output);
    let mut skipped: Vec<(String, String)> = Vec::new();
    let mut kept: Vec<&Change> = Vec::new();

    for change in &changes {
        match skip_change(change, config, options.include_tests) {
            Some(reason) => skipped.push((change.path.clone(), reason.to_owned())),
            None => kept.push(change),
        }
    }

    let ctx = Diff {
        options,
        config,
        root,
        merge_base,
        range,
        blobs: blobs(
            root,
            kept.iter()
                .flat_map(|c| [c.old_id.as_str(), c.new_id.as_str()]),
        )?,
    };
    let results = parallel::map(&kept, |change| ctx.score_file(change));
    let mut scored: Vec<FileScore> = Vec::new();
    let mut errors: Vec<(String, String)> = Vec::new();

    for (change, result) in kept.iter().zip(results) {
        match result {
            Ok(file) => scored.push(file),
            Err(error) => errors.push((change.path.clone(), error)),
        }
    }

    let totals = Totals::of(&scored, config);

    scored.sort_by(|a, b| b.priority.total_cmp(&a.priority));

    let signals = signals::of(&ctx, &totals, &scored, skipped.len());

    // A name taken from the code may hold `-->`, which would end the comment early.
    let json = signals.to_string().replace("-->", "--\\u003e");
    let markdown = markdown::render(&ctx, &totals, &scored, &skipped, &errors, &json)?;

    Ok(DiffReport { markdown, signals })
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Totals<'a> {
    pub(crate) diff: f64,
    pub(crate) impact: f64,
    pub(crate) diff_verdict: &'a Verdict,
    pub(crate) impact_verdict: &'a Verdict,
}

impl<'a> Totals<'a> {
    fn of(scored: &[FileScore], config: &'a Config) -> Self {
        let diff = round2(scored.iter().fold(0.0, |sum, f| sum + f.diff_nested));
        let impact = round2(scored.iter().fold(0.0, |sum, f| sum + f.impact));

        Self {
            diff,
            impact,
            diff_verdict: config.verdict_of(diff),
            // A net simplification gets the smallest verdict, not a negative one.
            impact_verdict: config.verdict_of(impact.max(0.0)),
        }
    }
}

fn skip_change(change: &Change, config: &Config, include_tests: bool) -> Option<&'static str> {
    if change.status == 'D' {
        Some("deleted")
    } else if change.status == 'R' && change.similarity == 100 {
        Some("rename (unchanged)")
    } else if change.symlink {
        Some("symbolic link")
    } else if !is_supported(&change.path) {
        Some("unsupported language")
    } else if config.is_excluded(&change.path) {
        Some("excluded by the policy")
    } else if !include_tests && config.is_test(&change.path) {
        Some("test (pass --include-tests)")
    } else {
        None
    }
}
