//! git calls and the parsing of their output.

use std::{
    collections::{HashMap, HashSet},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::LazyLock,
    thread,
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
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The content of each blob of `ids`, by id, from one git process. An id that git
/// does not have is left out.
pub(crate) fn blobs<'a>(
    root: &Path,
    ids: impl Iterator<Item = &'a str>,
) -> Result<HashMap<String, String>, String> {
    let failed = |error: std::io::Error| format!("git cat-file: {error}");
    let input: String = ids.flat_map(|id| [id, "\n"]).collect();
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    let stdin = child.stdin.take();
    // git answers while it reads: written from here, both sides would wait on a
    // full pipe.
    let output = thread::scope(|scope| {
        scope.spawn(|| stdin.map(|mut stdin| stdin.write_all(input.as_bytes())));

        child.wait_with_output()
    })
    .map_err(failed)?;

    if !output.status.success() {
        return Err(format!(
            "git cat-file: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    Ok(parse_blobs(&output.stdout))
}

/// Reads `git cat-file --batch`: `<id> <type> <size>`, a newline, `size` bytes
/// and a newline; or `<id> missing`.
fn parse_blobs(mut rest: &[u8]) -> HashMap<String, String> {
    let mut blobs = HashMap::new();

    while let Some(end) = rest.iter().position(|&byte| byte == b'\n') {
        let header = String::from_utf8_lossy(&rest[..end]);
        let mut fields = header.split(' ');
        let id = fields.next().unwrap_or_default();
        let size = fields.nth(1).and_then(|size| size.parse::<usize>().ok());

        rest = &rest[end + 1..];

        let Some(content) = size.and_then(|size| rest.get(..size)) else {
            continue;
        };

        blobs.insert(id.to_owned(), String::from_utf8_lossy(content).into_owned());
        rest = rest.get(content.len() + 1..).unwrap_or_default();
    }

    blobs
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
    /// The blobs of the file at the merge base and at head.
    pub(crate) old_id: String,
    pub(crate) new_id: String,
    /// The lines the diff touches; `None` when the patch does not tell, and git
    /// has to be asked about this file alone.
    pub(crate) lines: Option<ChangedLines>,
}

impl Change {
    pub(crate) fn is_added(&self) -> bool {
        self.status == 'A'
    }
}

/// Reads `git diff --raw -z --patch --unified=0`: the whole diff from one call.
/// First the records: `:<old mode> <new mode> <old id> <new id> <status>`, then
/// the path (two paths for a rename), each ended by NUL. Read this way a path is
/// never quoted. Then an empty field and the patch of each file, in the order of
/// the records.
pub(crate) fn parse_changes(output: &str) -> Vec<Change> {
    let (raw, diff) = output.split_once("\0\0").unwrap_or((output, ""));
    let mut fields = raw.split('\0');
    let mut changes: Vec<Change> = Vec::new();

    while let Some(record) = fields.next().filter(|record| !record.is_empty()) {
        let mut record = record.split(' ');
        let symlink = record.nth(1) == Some("120000");
        let old_id = record.next().unwrap_or_default().to_owned();
        let new_id = record.next().unwrap_or_default().to_owned();
        let state = record.next().unwrap_or_default();
        let status = state.chars().next().unwrap_or('M');
        let old_path = (status == 'R').then(|| fields.next()).flatten();
        let Some(path) = fields.next() else { break };

        changes.push(Change {
            status,
            path: path.to_owned(),
            old_path: old_path.map(str::to_owned),
            similarity: state.get(1..).and_then(|n| n.parse().ok()).unwrap_or(0),
            symlink,
            old_id,
            new_id,
            lines: None,
        });
    }

    let patches: Vec<&str> = diff.split("\ndiff --git ").collect();

    // The patches are matched by order, as their paths may be quoted. A change of
    // type (a file that became a link) has two patches: then none is matched.
    if patches.len() == changes.len() {
        for (change, patch) in changes.iter_mut().zip(patches) {
            change.lines = Some(parse_changed_lines(patch));
        }
    }

    pair_moved(&mut changes);

    changes
}

/// git pairs a delete+add as a rename only above ~50% similarity, so a file that
/// moved and grew shows as D+A and its old score would count as new. Such rows
/// are paired by basename when one file with it left and one came.
fn pair_moved(changes: &mut Vec<Change>) {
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

        let with_status = |changes: &[Change], status: char| -> Vec<usize> {
            (0..changes.len())
                .filter(|&i| changes[i].status == status && basename(&changes[i]) == base)
                .collect()
        };
        let (dels, adds) = (with_status(changes, 'D'), with_status(changes, 'A'));

        if let ([del], [add]) = (dels.as_slice(), adds.as_slice()) {
            let (old_path, old_id) = (changes[*del].path.clone(), changes[*del].old_id.clone());
            let add = &mut changes[*add];

            add.status = 'R';
            add.old_path = Some(old_path);
            add.old_id = old_id;
            add.similarity = 0;
            // Its patch is that of a new file, not of the edits since the move.
            add.lines = None;
            changes.remove(*del);
        }
    }
}

/// The lines a `git diff --unified=0` touches on each side.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ChangedLines {
    /// Lines of the old file that are removed or changed.
    pub(crate) removed: HashSet<usize>,
    /// Lines of the new file that are added or changed.
    pub(crate) added: HashSet<usize>,
}

static HUNK: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@"));

pub(crate) fn parse_changed_lines(diff: &str) -> ChangedLines {
    let mut lines = ChangedLines::default();
    let Ok(hunk) = HUNK.as_ref() else {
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
    fn blobs_are_read_by_size_and_missing_ones_left_out() {
        let blobs = parse_blobs(b"a1 blob 5\nx\ny\n\n\nb2 missing\nc3 blob 0\n\nd4 blob 2\nz\n\n");

        assert_eq!(blobs.len(), 3);
        assert_eq!(blobs["a1"], "x\ny\n\n");
        assert_eq!(blobs["c3"], "");
        assert_eq!(blobs["d4"], "z\n");
    }

    #[test]
    fn each_change_gets_the_lines_of_its_patch() {
        let output = ":100644 100644 a b M\0x.ts\0:000000 100644 0 c A\0y.ts\0\0\
                      diff --git a/x.ts b/x.ts\n@@ -3 +3,2 @@\n-a\n+b\n+c\n\
                      diff --git a/y.ts b/y.ts\n@@ -0,0 +1 @@\n+new\n";
        let changes = parse_changes(output);
        let added = |i: usize| changes[i].lines.clone().map(|lines| lines.added);

        assert_eq!(added(0), Some(HashSet::from([3, 4])));
        assert_eq!(added(1), Some(HashSet::from([1])));
        assert_eq!(
            (changes[0].old_id.as_str(), changes[1].new_id.as_str()),
            ("a", "c")
        );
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
