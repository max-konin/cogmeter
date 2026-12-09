//! git calls and the parsing of their output.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    process::Command,
};

use regex::Regex;

use crate::score::is_supported;

/// Top of the git checkout that contains `dir`.
pub fn repo_toplevel(dir: &Path) -> Result<PathBuf, String> {
    Ok(PathBuf::from(
        git(dir, &["rev-parse", "--show-toplevel"])?.trim(),
    ))
}

/// The output is parsed, so the user's own git settings must not shape it.
const SETTINGS: [&str; 4] = [
    // Paths as they are: by default git quotes and escapes non-ASCII names.
    "core.quotepath=off",
    // `always` would put colour codes before every `@@`.
    "color.ui=never",
    // Hunks are read as the changed lines: none may grow to join its neighbour.
    "diff.interHunkContext=0",
    // `copies` would report a copied file as `C`, with two paths.
    "diff.renames=true",
];

pub(crate) fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(SETTINGS.iter().flat_map(|setting| ["-c", setting]))
        .args(args)
        .output()
        .map_err(|error| format!("git {}: {error}", args.join(" ")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git {}: {}", args.join(" "), stderr.trim()));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[derive(Debug, Clone)]
pub(crate) struct Change {
    pub(crate) status: char,
    pub(crate) path: String,
    /// The base-side path of a rename (or of a delete+add paired by basename).
    pub(crate) old_path: Option<String>,
    pub(crate) similarity: u32,
    /// The head side is a symbolic link: its content is a path, not code.
    pub(crate) symlink: bool,
}

/// Reads `git diff --raw -z`: a record is
/// `:<old mode> <new mode> <old id> <new id> <status>`, then the path (two paths
/// for a rename), each ended by NUL. Read this way a path is never quoted.
pub(crate) fn parse_changes(raw: &str) -> Vec<Change> {
    let mut fields = raw.split('\0');
    let mut changes: Vec<Change> = Vec::new();

    while let Some(record) = fields.next().filter(|record| !record.is_empty()) {
        let mut record = record.split(' ');
        let symlink = record.nth(1) == Some("120000");
        let state = record.nth(2).unwrap_or_default();
        let status = state.chars().next().unwrap_or('M');
        let old_path = (status == 'R').then(|| fields.next()).flatten();
        let Some(path) = fields.next() else { break };

        changes.push(Change {
            status,
            path: path.to_owned(),
            old_path: old_path.map(str::to_owned),
            similarity: state.get(1..).and_then(|n| n.parse().ok()).unwrap_or(0),
            symlink,
        });
    }

    // git pairs a delete+add as a rename only above ~50% similarity, so a file
    // that moved and grew shows as D+A and its old score would count as new.
    // Pair such rows by basename when one file with it left and one came.
    let basename = |c: &Change| c.path.rsplit('/').next().unwrap_or("").to_owned();
    let mut deleted_bases: Vec<String> = Vec::new();

    for c in changes.iter().filter(|c| c.status == 'D') {
        let base = basename(c);
        if !deleted_bases.contains(&base) {
            deleted_bases.push(base);
        }
    }

    for base in deleted_bases {
        if !is_supported(&base) {
            continue;
        }

        let dels: Vec<usize> = (0..changes.len())
            .filter(|&i| changes[i].status == 'D' && basename(&changes[i]) == base)
            .collect();
        let adds: Vec<usize> = (0..changes.len())
            .filter(|&i| changes[i].status == 'A' && basename(&changes[i]) == base)
            .collect();

        if let ([del], [add]) = (dels.as_slice(), adds.as_slice()) {
            let old_path = changes[*del].path.clone();
            let add = &mut changes[*add];

            add.status = 'R';
            add.old_path = Some(old_path);
            add.similarity = 0;
            changes.remove(*del);
        }
    }

    changes
}

/// Reads `git diff --numstat -z --no-renames`: `<added>\t<deleted>\t<path>` records.
pub(crate) fn parse_numstat(numstat: &str) -> Vec<(String, usize, usize)> {
    numstat
        .split('\0')
        .filter_map(|record| {
            let mut parts = record.splitn(3, '\t');
            let (a, d, p) = (parts.next()?, parts.next()?, parts.next()?);

            Some((p.to_owned(), a.parse().unwrap_or(0), d.parse().unwrap_or(0)))
        })
        .collect()
}

pub(crate) fn churn_of_diff(diff: &str) -> (usize, usize) {
    let added = diff
        .lines()
        .filter(|l| l.starts_with('+') && !l.starts_with("+++"))
        .count();
    let deleted = diff
        .lines()
        .filter(|l| l.starts_with('-') && !l.starts_with("---"))
        .count();

    (added, deleted)
}

/// The lines a `git diff --unified=0` touches on each side.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ChangedLines {
    /// Lines of the old file that are removed or changed.
    pub(crate) removed: HashSet<usize>,
    /// Lines of the new file that are added or changed.
    pub(crate) added: HashSet<usize>,
}

pub(crate) fn parse_changed_lines(diff: &str) -> ChangedLines {
    let mut lines = ChangedLines::default();
    let Ok(hunk) = Regex::new(r"(?m)^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@") else {
        return lines;
    };

    for captures in hunk.captures_iter(diff) {
        let number = |i: usize, default: usize| {
            captures
                .get(i)
                .map_or(default, |c| c.as_str().parse().unwrap_or(0))
        };

        // A missing count means one line; a count of 0 means none on that side.
        lines
            .removed
            .extend(number(1, 0)..number(1, 0) + number(2, 1));
        lines
            .added
            .extend(number(3, 0)..number(3, 0) + number(4, 1));
    }

    lines
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn diff_helpers() {
        let diff = "--- a/x\n+++ b/x\n@@ -1,2 +1,3 @@\n-old\n+new\n@@ -9 +10 @@\n-  \n\
                    @@ -20,2 +20,0 @@\n-gone\n@@ -30,0 +29 @@\n+new\n";
        let lines = parse_changed_lines(diff);

        assert_eq!(lines.added, HashSet::from([1, 2, 3, 10, 29]));
        assert_eq!(lines.removed, HashSet::from([1, 2, 9, 20, 21]));
    }

    #[test]
    fn delete_and_add_with_the_same_basename_pair_as_a_rename() {
        let record = |status: &str, path: &str| format!(":100644 100644 0 0 {status}\0{path}\0");
        let raw = [
            record("D", "src/foo.ts"),
            record("A", "src/foo/foo.ts"),
            record("D", "src/index.ts"),
            record("D", "app/index.ts"),
            record("A", "lib/index.ts"),
        ]
        .concat();
        let changes = parse_changes(&raw);
        let paths: Vec<(char, &str, Option<&str>)> = changes
            .iter()
            .map(|c| (c.status, c.path.as_str(), c.old_path.as_deref()))
            .collect();

        assert_eq!(
            paths,
            [
                ('R', "src/foo/foo.ts", Some("src/foo.ts")),
                // Two files left with this name: no telling which one moved.
                ('D', "src/index.ts", None),
                ('D', "app/index.ts", None),
                ('A', "lib/index.ts", None),
            ]
        );
    }
}
