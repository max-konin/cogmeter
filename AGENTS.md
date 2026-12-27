# AGENTS.md

cogmeter scores how much cognitive complexity a code change adds, per function, with a
configurable policy. It is a Rust crate on tree-sitter. Languages: TypeScript
(`.ts`, `.tsx`, `.mts`, `.cts`), JavaScript (`.js`, `.jsx`, `.mjs`, `.cjs`), Rust (`.rs`), Ruby (`.rb`, `.rake`) and Python (`.py`).

Read `PDR.md` before design work: the problem, the metric model and how it differs from
Sonar, the target architecture, the plan and the open questions. It is intent, not a
description of what exists.

## Commands

- All Rust checks: `scripts/check.sh` — `cargo fmt --check`, `cargo clippy` with warnings as
  errors, `cargo test`. Run it before you report a change as done.
- Fix formatting with `cargo fmt --all`. Never silence a lint to pass: fix the code, or put
  `#[expect(clippy::name, reason = "...")]` on the one item with a real reason.
- Git hooks live in `.githooks`; enable them once per clone with
  `git config core.hooksPath .githooks`. `pre-commit` formats the staged Rust files and runs
  clippy; `pre-push` runs `scripts/check.sh`. Do not bypass them with `--no-verify`.
- CI (`.github/workflows/ci.yml`) runs `scripts/check.sh --coverage` on every pull request
  and on `main` — the same checks, with the tests run once under `cargo llvm-cov`: a table in a comment of the pull request, and a
  failure under 98% of lines. Dependabot (`.github/dependabot.yml`) opens grouped updates once a month; CI
  merges its patch and minor ones when the checks pass, a major one waits for a person.
- The toolchain is pinned in `rust-toolchain.toml`, so rustfmt and clippy agree everywhere.
  Bump it on purpose, in its own change: a new clippy brings new lints.
- Score a diff: `cargo run -- diff <base> <head> --repo-root <repo> [--config <toml>]`.
  Also `repo`, `files`, `compare`, `config`; see `cargo run -- --help`.

## Rust style

The formatter and the linter carry most of it: `rustfmt.toml` is the Rust Style Guide
defaults; `[workspace.lints]` in `Cargo.toml` turns on clippy `all` and `pedantic` and denies
`unsafe`, `unwrap`, `expect`, `panic!`, `todo!`, `dbg!` outside tests. What they cannot check:

- **Library plus thin binary.** Logic lives in the library (`src/lib.rs`) and is tested
  there; `main.rs` parses arguments, calls the library, prints, and picks the exit code.
- **Errors, not panics.** A function that can fail returns `Result`. An error names what was
  being done and on what (`<path>: <cause>`); messages are lowercase with no trailing dot.
  Errors go to stderr with a non-zero exit code, results to stdout and nothing else there —
  the output is parsed by agents.
- **Naming** follows the Rust API Guidelines: no `get_` prefix on getters; `as_` is free and
  borrowed, `to_` is expensive, `into_` consumes; `iter` / `iter_mut` / `into_iter`.
- **Types** derive `Debug` always, and `Clone`, `PartialEq`, `Eq`, `Hash`, `Default` when they
  make sense. Prefer a newtype or an enum to a bare `bool` or `String` argument.
- **Visibility:** private by default; `pub` only for what the binary or another crate uses.
  Items shared between modules of the crate are `pub(crate)`.
- **Modules:** a module with submodules is `foo.rs` next to a `foo/` folder, not
  `foo/mod.rs` (the Rust 2018 layout).
- **Blank lines separate the steps of a function:** one between a group of `let`
  and the code that uses it, one before and after an `if`/`for`/`match` block, one
  before the value a function returns. A `let mut x` and the calls that fill `x` stay
  together. Bodies of two or three lines stay tight. rustfmt keeps these lines but
  does not add them.
- **A variable used once must earn its name.** Keep it when the name says what the
  expression does not, when the expression has a `?`, when rustfmt would spread the
  inlined call over many lines, or when the borrow checker needs the value to live.
  Otherwise write the expression where it is used. A step with a meaning of its own
  is a function (`changed_lines`), not a variable; do not make a function only to
  hide a variable.
- **Take borrowed, return owned:** `&str` and `&[T]` in parameters, not `&String` or `&Vec<T>`.
- **Dependencies:** add one only for work that is not a few lines of std; name the reason in
  the change. Prefer crates the ecosystem already converged on.
- **Tests:** unit tests sit next to the code in `#[cfg(test)] mod tests` — the policy
  is tested on `Config::score`, not through a parsed file. `crates/cogmeter/tests/`
  holds only end-to-end tests. Test behaviour through the public function, not internals.
- **Each language is tested end to end through the binary.** A language is a folder
  `tests/fixtures/<language>/`: `base/` and `head/` are two versions of a small repo,
  `cogmeter.toml` is its policy, `light.toml` a second policy for `compare`, and
  `expected/` holds what each command prints (`diff.md`, `repo.txt`, `files.txt`,
  `compare.txt`, `config.toml`, …). `tests/e2e.rs` builds a git repo from each folder,
  runs the `cogmeter` binary and compares. A new case is a new file in `head/src/` (and
  in `base/src/` when the case is a change); no Rust needed. After a change that is
  meant to move an output, write the files again with
  `COGMETER_BLESS=1 cargo test --test e2e` and read the diff of `expected/` as you
  would read code — a blessed number is only as right as that reading.
- **Coverage:** `cargo llvm-cov --workspace --show-missing-lines` (needs
  `cargo install cargo-llvm-cov`). Lines are covered at 98%; keep it there. A branch
  of the report is covered by a fixture that reaches it, not by a unit test of the
  renderer.
- **The report shows a file's total and its three heaviest functions**, not every
  function. What it cannot show — the qualified name of each function, the line a
  function starts on, what a policy key changes — is a unit test in the adapter
  (`score/language/<name>.rs`).
- **Source code in tests is a fixture file**, not a string in Rust: a real source file
  under `tests/fixtures/<language>/`, readable and highlighted in an editor. A unit
  test reads it with `include_str!`.

Sources, for questions the list does not answer:
[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html),
[Rust Style Guide](https://doc.rust-lang.org/style-guide/),
[Clippy lints](https://rust-lang.github.io/rust-clippy/stable/index.html),
[Command Line Applications in Rust](https://rust-cli.github.io/book/).

## Layout

- `crates/cogmeter/src/score/` — the scoring. `language.rs` is the `Language` trait (what
  counts, what nests, what is a function and its name) and asks each adapter whether
  a file is its own; `language/<name>.rs` are the adapters; `walk.rs` scores a file or each
  function the same way for every language. An adapter describes syntax and never gets
  the policy: `side_effect_receivers` and `hof_callbacks` are applied in `language.rs`,
  once for all languages.
- `crates/cogmeter/src/report/` — the reports: `diff.rs` drives the diff report
  (markdown + hidden `<!--SIGNALS {json} -->`), `file.rs` scores one changed file,
  `signals.rs` builds the JSON, `git.rs` calls git, `format.rs` prints numbers,
  `repo.rs` and `compare.rs` the other commands. The shape of the markdown is the
  template `diff.md.jinja` (minijinja, built into the binary); `markdown.rs` only
  prepares its cells. Change the wording or the order of sections in the template,
  not in Rust.
- `crates/cogmeter/src/config.rs` — the policy: defaults, TOML loading, strict validation.
  What depends on a repo's conventions is a policy key: `exclude` (paths never
  scored) and `tests` (what a test file is).
  `main.rs` — the thin `cogmeter` binary.
- `scripts/check.sh`, `.githooks/` — checks, git hooks.
- `cogmeter.example.toml` — every policy key with its default value.
- `skills/` — skills shipped to users of the tool. `.agents/skills/` — skills for working
  on this repo. They are different things; do not mix them.

## Adding a language

1. Add the tree-sitter grammar crate (one dependency, named in the change).
2. `score/language/<name>.rs`: implement `Language`; map the grammar's node kinds to the
   categories of `PDR.md`. Give it a `for_path` that knows its file names and call it from `language::for_path`. Give the
   policy what it needs: `call_receiver` (the `logger` of a logging call in that
   language) and `Depth::DeeperInCallbacks` for the arguments of its `map`/`each`.
   Unit-test both in the adapter, as `typescript.rs` does.
3. `tests/fixtures/<name>/`: `head/src/` with files that cover every category, nesting
   and the naming of functions (methods, closures, nested); `base/src/` with the old
   version of the files that show a change; `cogmeter.toml` and `light.toml`. Write
   `expected/` with
   `COGMETER_BLESS=1 cargo test --test e2e`. Fixtures call names they never
   declare: turn off the editor's checks for them where the language allows
   (`// @ts-nocheck` on the first line of TS).
4. Check that the default `tests` pattern of the policy matches the test files of that
   language; widen it if not (in `config.rs` and `cogmeter.example.toml`).

## Rules that are easy to break

- **Defaults are a contract.** Thresholds and other people's reports depend on them.
  Changing a default weight, category or threshold is a breaking change; say so, do not
  slip it into a refactor.
- **Two copies of the defaults must agree:** the `Default` impls in
  `crates/cogmeter/src/config.rs` and `cogmeter.example.toml`. The
  lists (`side_effect_receivers`, `[[risk]]`) are empty by default and filled only in the
  example. `[[verdict]]` is a list with defaults (S, M, L, XL): one `[[verdict]]` in a
  policy replaces the whole list, it does not add to it. A test parses the example and compares the rest with the defaults.
  A new policy key goes into both in the same change.
- **Unknown policy keys are errors.** Never make the parser lenient:
  a typo in a weight must not silently score with the default.
- **TOML scoping:** a top-level key written after the first `[table]` belongs to that table.
  Keep top-level keys (`side_effect_receivers`) above `[weights]` in every example.
- **Weights may be fractional.** Round with `round2` where scores are summed or subtracted,
  or reports fill with float noise.
- **Thresholds are calibrated for the default weights.** A policy that lowers weights needs
  its own thresholds; do not "fix" a policy by touching the defaults.
- **The SIGNALS JSON is an interface.** Skills and agents parse it. Renaming or removing a
  field breaks them; adding fields is fine.
- **A `switch` or `match` is one branch**, whatever the number of its cases: a list of
  cases is read as a table. What a case holds sits one level deeper.
- **An `else if` is not nesting.** A chain of them is counted at the depth of its first
  `if`, whatever the tree says (`Language::is_else_if`). An `if` inside an `else { }`
  block is nesting.
- **Function matching is by qualified name.** A closure with no name inside a function
  is scored as part of that function, so it needs no name. Only one at the top of a
  file stands alone, named by the text of its line before it (`it("works")`,
  `app.get("/users")`, `export default`), or by the first line of its statement when
  it starts a line. Two with the same text are told apart by
  order (`setTimeout`, `setTimeout#1`): adding one above shifts the rest of that
  name only. Known weakness — do not build on the numbering.
- **No repo conventions in the code.** Which paths are skipped and what a test is come
  from the policy; what a file name means in a language (`.d.ts`) is in its adapter.
  Do not hard-code a folder or file name of one repo. The numbers of the
  review order are policy keys too: `[thresholds]` and `[priority]`.
- **Out of scope: test coverage.** Whether a change has a test is measured by running
  tests with coverage, not by pairing file names. The `noDirectSpec` flag did that
  and was removed on purpose; do not add it back.
- **Out of scope: blast radius.** Who consumes a changed export, which services a change
  reaches — that is dependency analysis, not cognitive complexity. It was removed on
  purpose; do not add it back.

## Scope

- Not implemented: languages other than TypeScript, JavaScript, Rust, Ruby and Python, the neutral description between
  language and metric (PDR layer 1), the CLI that installs skills, publishing to crates.io
  or npm. `PDR.md` describes intent; check the code before you rely on a sentence there.
- JavaScript has no adapter of its own: `score/language/typescript.rs` reads it with
  the TSX grammar and the same rules, and its fixtures are `tests/fixtures/javascript/`.
  A function assigned to `exports` or to a prototype is named by its line
  (`Queue.prototype.push`, `exports.read`).
- Rust: `?` is free; a tuple struct or enum variant (`Some(x)`) is not a call; a method
  called with no arguments (`xs.iter()`, `s.to_owned()`) is not a call either; a macro
  is one call, and what it holds is read as tokens, since the grammar has no tree for
  it: a branch, a loop, `&&`/`||` and a call count as in plain code, a guess that
  is right for macros that take plain expressions; the body of `macro_rules!` is
  not read; code under `#[cfg(test)]` is never
  scored, `--include-tests` or not.
- Ruby: a method called on a receiver with no arguments and no block (`order.total`,
  `xs.first`) is not a call, since the grammar cannot tell it from an attribute; with no arguments
  a name that ends in `?` is free and one that ends in `!` is a call, receiver or not; a
  bare word (`run`) is read as a variable, so a call written that way is not counted;
  `yield` is a call, `raise` an exception, `loop do` a loop, `require` nothing; a
  `begin` counts and nests only with a `rescue` or `ensure`; a method is named
  `Order#total` or `Order.find` by its nearest class or module; a constant in the
  body of a class or module can be declarative, not only one at the top of a file.
- Python: a comprehension or a generator expression is one loop, however many `for`
  it has, and what it holds sits one level deeper under `nesting.hof_callbacks`, as
  the arguments of `map`, `filter` and `reduce` do; its `if` is a branch, the guard of
  a `case` is free; `with` counts nothing and nests nothing; `await f()` is only the
  await and `raise Error(x)` only the raise; `:=` is an assignment, `count: int` is
  not; a method is named `Order.total` by the class it is written in; an assignment
  in the body of a class (a model field) can be declarative; a `.pyi` stub is not
  scored.
- Known parser gap: tree-sitter-typescript 0.23 does not parse `await using` (TS 5.2),
  so such functions score a little higher; the report lists such files under "Not fully
  parsed". tree-sitter-ruby 0.23 does not parse a block passed on without a name
  (Ruby 3.1) when a line break follows the `&`: `form x, &` with no parentheses, or `&`
  on its own line before the `)`. `form(x, &)` parses. The note at the top of
  `score/language/ruby.rs` has the upstream issues.

## Conventions

- Simple English in code, comments, docs and commit messages.
- Code comments explain why, not what.
- Commit only when asked.
