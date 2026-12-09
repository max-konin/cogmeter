//! The diff report: per changed file, the score of the changed lines and the
//! delta of each touched function, then review priorities.

use std::{
    collections::HashSet,
    fmt::Write as _,
    path::{Path, PathBuf},
};

use serde_json::{json, Value};

use super::{
    file::FileScore,
    format::{encode_uri, json_num},
    git::{git, parse_changes, parse_numstat, Change},
    markdown,
    signals::{file_signal, review_first, risk_flags},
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

    pub(crate) fn show(&self, rev: &str, path: &str) -> Result<String, String> {
        git(self.root, &["show", &format!("{rev}:{path}")])
    }
}

/// Score what `head` adds on top of its merge base with `base`.
pub fn diff(options: &DiffOptions, config: &Config) -> Result<DiffReport, String> {
    let root = options.repo_root.as_path();
    let range = format!("{}...{}", options.base, options.head);
    let raw = git(
        root,
        &["diff", "--no-ext-diff", "--raw", "-z", "-M", &range],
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
    let changes = parse_changes(&raw);
    let churn = git(
        root,
        &[
            "diff",
            "--no-ext-diff",
            "--numstat",
            "-z",
            "--no-renames",
            &range,
        ],
    )
    .map(|s| parse_numstat(&s))
    .unwrap_or_default();
    let spec_bases: HashSet<String> = changes
        .iter()
        .filter_map(|c| config.tested_name(&c.path))
        .collect();
    let ctx = Diff {
        options,
        config,
        root,
        merge_base,
        range,
    };

    let mut skipped: Vec<(String, String)> = Vec::new();
    let mut scored: Vec<FileScore> = Vec::new();
    let mut errors: Vec<(String, String)> = Vec::new();

    for change in &changes {
        let reason = skip_change(change, config, options.include_tests);

        if let Some(reason) = reason {
            skipped.push((change.path.clone(), reason.to_owned()));
            continue;
        }

        match ctx.score_file(change, &spec_bases, &churn) {
            Ok(file) => scored.push(file),
            Err(error) => errors.push((change.path.clone(), error)),
        }
    }

    let totals = Totals::of(&scored, config);

    scored.sort_by(|a, b| b.priority.total_cmp(&a.priority));

    let signals = json!({
        "pr": options.pr,
        "repo": options.repo,
        "headSha": options.head_sha,
        "base": options.base,
        "head": options.head,
        "totals": {
            "diffNested": json_num(totals.diff),
            "impact": json_num(totals.impact),
            "diffVerdict": totals.diff_verdict.label,
            "impactVerdict": totals.impact_verdict.label,
            "filesScored": scored.len(),
            "filesSkipped": skipped.len(),
        },
        "files": scored.iter().map(|f| file_signal(&ctx, f)).collect::<Vec<_>>(),
        "reviewFirst": review_first(&ctx, &scored),
        "riskFlags": risk_flags(&ctx, &scored),
    });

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
