//! Reports over the working tree: the heaviest functions, and whole-file scores.

use std::{fmt::Write as _, fs, path::Path};

use super::{format::num, git::git, parallel};
use crate::{
    config::Config,
    score::{is_supported, FileResult, Source},
};

/// Options of the `repo` report.
#[derive(Debug, Clone, Default)]
pub struct RepoOptions {
    pub top: usize,
    pub min: f64,
    pub include_tests: bool,
    pub pathspecs: Vec<String>,
}

/// The tracked files that the report scores.
fn tracked_files(
    root: &Path,
    options: &RepoOptions,
    config: &Config,
) -> Result<Vec<String>, String> {
    let mut args = vec!["ls-files", "-z", "--"];
    args.extend(options.pathspecs.iter().map(String::as_str));

    Ok(git(root, &args)?
        .split('\0')
        .filter(|p| {
            is_supported(p)
                && !config.is_excluded(p)
                && (options.include_tests || !config.is_test(p))
        })
        .map(str::to_owned)
        .collect())
}

/// Score, `path:line` and name of a function.
type Row = (f64, String, String);

/// The functions of one file that score `min` or more.
fn heavy_functions(root: &Path, rel: &str, min: f64, config: &Config) -> Result<Vec<Row>, String> {
    let path = root.join(rel);

    // The content of a link is counted once, under the name of its target.
    if path.is_symlink() {
        return Ok(Vec::new());
    }

    // Tracked but deleted in the working tree.
    let Ok(text) = fs::read_to_string(path) else {
        return Ok(Vec::new());
    };

    Ok(Source::parse(rel, text)?
        .count_functions(config)
        .into_iter()
        .filter(|f| f.nested_ops >= min)
        .map(|f| {
            (
                f.nested_ops,
                format!("{rel}:{}", f.start_line),
                f.qualified_name,
            )
        })
        .collect())
}

/// The heaviest functions among the tracked files of the working tree.
pub fn repo(root: &Path, options: &RepoOptions, config: &Config) -> Result<String, String> {
    let files = tracked_files(root, options, config)?;
    let mut rows: Vec<Row> = Vec::new();

    for of_file in parallel::map(&files, |rel| {
        heavy_functions(root, rel, options.min, config)
    }) {
        rows.extend(of_file?);
    }

    rows.sort_by(|a, b| b.0.total_cmp(&a.0));

    let mut out = format!(
        "{} files, {} functions with nestedOps >= {}\n\n",
        files.len(),
        rows.len(),
        num(options.min)
    );

    for (score, place, name) in rows.iter().take(options.top) {
        let _ = writeln!(out, "{:>5}  {place}  {name}", num(*score));
    }

    Ok(out)
}

/// Whole-file scores and the heaviest nodes of each file.
pub fn files(root: &Path, paths: &[String], config: &Config) -> Result<String, String> {
    let mut results = Vec::new();

    for rel in paths {
        let path = root.join(rel);
        let text =
            fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;

        results.push((rel, Source::parse(rel, text)?.count_file(config, None)));
    }

    let width = |f: &dyn Fn(&(&String, FileResult)) -> usize, min: usize| {
        results.iter().map(f).max().unwrap_or(0).max(min)
    };
    let w_file = width(&|(p, _)| p.len(), 4);
    let w_ops = width(&|(_, r)| num(r.ops).len(), 3);
    let w_nested = width(&|(_, r)| num(r.nested_ops).len(), 10);
    let mut out = format!(
        "{:w_file$} | {:w_ops$} | {:w_nested$} | verdict\n{}-+-{}-+-{}-+--------\n",
        "file",
        "ops",
        "nested_ops",
        "-".repeat(w_file),
        "-".repeat(w_ops),
        "-".repeat(w_nested)
    );

    for (path, r) in &results {
        let _ = writeln!(
            out,
            "{path:w_file$} | {:w_ops$} | {:w_nested$} | {}",
            num(r.ops),
            num(r.nested_ops),
            config.verdict_of(r.nested_ops).label
        );
    }

    out.push_str("\nTop contributors per file:\n");

    for (path, r) in &results {
        let _ = writeln!(out, "\n  {path}");

        if r.top_contributors.is_empty() {
            out.push_str("    (none)\n");
        }

        for c in &r.top_contributors {
            let _ = writeln!(out, "    L{}\t{}\t+{}", c.line, c.kind, num(c.weight));
        }
    }

    Ok(out)
}
