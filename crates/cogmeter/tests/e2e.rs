//! Every language end to end, through the `cogmeter` binary. For each folder of
//! `tests/fixtures/` a small git repo is built from its `base` and `head` (two
//! commits) with its `cogmeter.toml`, each command runs on it, and the output
//! must equal the file of that command in `expected/`.
//! After a change that is meant to move an output, write the files again with
//! `COGMETER_BLESS=1 cargo test --test e2e` and read their diff.
#![cfg(test)]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn git(repo: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
        .args(args)
        // The developer's own git settings (hooks, signing) must not reach the test.
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()
        .unwrap();

    assert!(status.success(), "git {args:?}");
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();

    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());

        let kind = entry.file_type().unwrap();

        if kind.is_dir() {
            copy_tree(&entry.path(), &target);
        } else if kind.is_symlink() {
            std::os::unix::fs::symlink(fs::read_link(entry.path()).unwrap(), target).unwrap();
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// A git repo with the tag `base` and the branch `main`, built from a fixture folder.
fn build_repo(name: &str, language: &str) -> PathBuf {
    let fixtures = fixtures().join(language);
    let repo = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&repo);

    copy_tree(&fixtures.join("base"), &repo);
    fs::copy(fixtures.join("cogmeter.toml"), repo.join("cogmeter.toml")).unwrap();
    git(&repo, &["init", "--quiet", "--initial-branch=main"]);
    git(&repo, &["add", "--all", "--force"]);
    git(&repo, &["commit", "--quiet", "--message=base"]);
    git(&repo, &["tag", "base"]);

    fs::remove_dir_all(repo.join("src")).unwrap();
    copy_tree(&fixtures.join("head"), &repo);
    git(&repo, &["add", "--all", "--force"]);
    git(&repo, &["commit", "--quiet", "--message=head"]);

    repo
}

fn cogmeter(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cogmeter"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

/// What a command prints; it must succeed and keep stderr empty.
fn stdout(dir: &Path, args: &[&str]) -> String {
    let output = cogmeter(dir, args);
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert!(output.status.success(), "cogmeter {args:?}: {stderr}");
    assert_eq!(stderr, "", "cogmeter {args:?}");

    String::from_utf8(output.stdout).unwrap()
}

/// The files directly in `src`, for the `files` command.
fn source_files(repo: &Path) -> Vec<String> {
    let mut files: Vec<String> = fs::read_dir(repo.join("src"))
        .unwrap()
        .map(Result::unwrap)
        .filter(|entry| entry.file_type().unwrap().is_file())
        .map(|entry| format!("src/{}", entry.file_name().into_string().unwrap()))
        .collect();
    files.sort();

    files
}

#[test]
fn each_command_prints_the_expected_file_for_each_language() {
    let mut languages: Vec<String> = fs::read_dir(fixtures())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    languages.sort();
    assert!(!languages.is_empty(), "no fixtures");

    let mut differ = Vec::new();

    for language in languages {
        let repo = build_repo(&format!("e2e-{language}"), &language);
        let light = fixtures().join(&language).join("light.toml");
        let light = light.to_str().unwrap();
        let files = source_files(&repo);

        let mut files_args = vec!["files", "."];
        files_args.extend(files.iter().map(String::as_str));

        let link_args = ["--pr", "7", "--repo", "acme/shop", "--head-sha", "0123abc"];
        let mut diff_args = vec!["diff", "base", "main"];
        diff_args.extend(link_args);

        let outputs = [
            ("diff.md", stdout(&repo, &diff_args)),
            (
                "diff-with-tests.md",
                stdout(&repo, &["diff", "base", "main", "--include-tests"]),
            ),
            (
                "compare.txt",
                stdout(&repo, &["compare", "base", "main", light]),
            ),
            ("repo.txt", stdout(&repo, &["repo"])),
            (
                "repo-top.txt",
                stdout(
                    &repo,
                    &[
                        "repo",
                        ".",
                        "src",
                        "--top",
                        "3",
                        "--min",
                        "5",
                        "--include-tests",
                    ],
                ),
            ),
            ("files.txt", stdout(&repo, &files_args)),
            ("config.toml", stdout(&repo, &["config"])),
        ];

        for (name, output) in outputs {
            let expected = fixtures().join(&language).join("expected").join(name);

            if env::var_os("COGMETER_BLESS").is_some() {
                fs::write(&expected, &output).unwrap();
            }

            if output != fs::read_to_string(&expected).unwrap_or_default() {
                differ.push(format!("{language}/expected/{name}"));
            }
        }
    }

    assert!(differ.is_empty(), "the output differs from: {differ:#?}");
}

/// Colours, an external diff tool, wide hunks, copy detection: settings a developer
/// may have, each of which changes what git prints.
const HOSTILE_GIT_SETTINGS: [(&str, &str); 4] = [
    ("color.ui", "always"),
    ("diff.external", "false"),
    ("diff.interHunkContext", "5"),
    ("diff.renames", "copies"),
];

#[test]
fn the_git_settings_of_the_user_do_not_change_the_report() {
    let repo = build_repo("e2e-git-settings", "typescript");
    let mut command = Command::new(env!("CARGO_BIN_EXE_cogmeter"));
    command
        .current_dir(&repo)
        .args(["diff", "base", "main", "--include-tests"])
        .env("GIT_CONFIG_COUNT", HOSTILE_GIT_SETTINGS.len().to_string());

    for (i, (key, value)) in HOSTILE_GIT_SETTINGS.iter().enumerate() {
        command
            .env(format!("GIT_CONFIG_KEY_{i}"), key)
            .env(format!("GIT_CONFIG_VALUE_{i}"), value);
    }

    let output = command.output().unwrap();
    let expected = fixtures().join("typescript/expected/diff-with-tests.md");

    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout).unwrap() == fs::read_to_string(expected).unwrap(),
        "the report differs from expected/diff-with-tests.md"
    );
}

/// A failing command prints nothing to stdout, and `cogmeter: <what>` to stderr.
fn failure(dir: &Path, args: &[&str]) -> String {
    let output = cogmeter(dir, args);
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert!(!output.status.success(), "cogmeter {args:?} succeeded");
    assert!(
        output.stdout.is_empty(),
        "cogmeter {args:?} wrote to stdout"
    );
    assert!(stderr.starts_with("cogmeter: "), "{stderr}");

    stderr
}

#[test]
fn a_failure_goes_to_stderr_with_a_failure_code() {
    let repo = build_repo("e2e-failures", "typescript");
    let outside = env::temp_dir();

    let no_base = failure(&repo, &["diff", "no-such-ref", "main"]);
    assert!(
        no_base.contains("make sure 'no-such-ref' exists locally"),
        "{no_base}"
    );

    let no_policy = failure(&repo, &["diff", "base", "main", "--config", "missing.toml"]);
    assert!(no_policy.contains("missing.toml: "), "{no_policy}");

    let no_file = failure(&repo, &["files", ".", "src/missing.ts"]);
    assert!(no_file.contains("src/missing.ts: "), "{no_file}");

    let no_language = failure(&repo, &["files", ".", "README.md"]);
    assert!(
        no_language.contains("README.md: no language for this file"),
        "{no_language}"
    );

    let no_checkout = failure(&outside, &["diff", "base", "main"]);
    assert!(no_checkout.contains("git rev-parse"), "{no_checkout}");

    fs::write(repo.join("cogmeter.toml"), "[weights]\nbranches = 1\n").unwrap();
    let bad_policy = failure(&repo, &["config"]);
    assert!(bad_policy.contains("cogmeter.toml: "), "{bad_policy}");
}
