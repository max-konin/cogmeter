# AGENTS.md

cogmeter scores how much cognitive complexity a code change adds, per function, with a
configurable policy. `ts/` is the working reference implementation for TypeScript. The
Rust crate is where the multi-language version will be built; today it only reads the
policy file.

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
- The toolchain is pinned in `rust-toolchain.toml`, so rustfmt and clippy agree everywhere.
  Bump it on purpose, in its own change: a new clippy brings new lints.
- `ts/` is temporary (see Scope) and has no lint or typecheck. When you change it, run
  `pnpm -C ts test`; install with `pnpm -C ts install --ignore-workspace`. Node 24 runs
  `.mts` directly.
- Score a diff: `node ts/src/diff-complexity.mts <base> <head> --repo-root <repo> [--config <toml>]`.
- Compare policies on one diff: `node ts/src/compare-policies.mts <repo> <base> <head> [policy.toml ...]`.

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
- **Take borrowed, return owned:** `&str` and `&[T]` in parameters, not `&String` or `&Vec<T>`.
- **Dependencies:** add one only for work that is not a few lines of std; name the reason in
  the change. Prefer crates the ecosystem already converged on.
- **Tests** sit next to the code in `#[cfg(test)] mod tests`; tests that drive the binary go
  to `crates/cogmeter/tests/`. Test behaviour through the public function, not internals.

Sources, for questions the list does not answer:
[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html),
[Rust Style Guide](https://doc.rust-lang.org/style-guide/),
[Clippy lints](https://rust-lang.github.io/rust-clippy/stable/index.html),
[Command Line Applications in Rust](https://rust-cli.github.io/book/).

## Layout

- `ts/src/lib.mts` — the scoring: node → category → weight × depth, per file and per function.
- `ts/src/config.mts` — the policy: defaults, TOML loading, strict validation.
- `ts/src/diff-complexity.mts` — the diff report (markdown + hidden `<!--SIGNALS {json} -->`).
- `ts/src/repo-complexity.mts`, `counter.mts`, `compare-policies.mts` — small CLIs over the lib.
- `crates/cogmeter/src/lib.rs` — the library; `config.rs` is the same policy in Rust.
  `main.rs` is the thin `cogmeter` binary.
- `scripts/check.sh`, `.githooks/` — checks and git hooks.
- `cogmeter.example.toml` — every policy key with its default value.
- `skills/` — skills shipped to users of the tool. `.agents/skills/` — skills for working
  on this repo. They are different things; do not mix them.

## Rules that are easy to break

- **Defaults are a contract.** Thresholds and other people's reports depend on them.
  Changing a default weight, category or threshold is a breaking change; say so, do not
  slip it into a refactor.
- **Three copies of the defaults must agree:** `DEFAULTS` in `ts/src/config.mts`,
  `Default` impls in `crates/cogmeter/src/config.rs`, and `cogmeter.example.toml`. The
  lists (`side_effect_receivers`, `[[risk]]`) are empty by default and filled only in the
  example. Each implementation has a test that parses the example and compares the rest
  with its defaults.
  A new policy key goes into all three in the same change.
- **Unknown policy keys are errors** in both implementations. Never make the parser lenient:
  a typo in a weight must not silently score with the default.
- **TOML scoping:** a top-level key written after the first `[table]` belongs to that table.
  Keep top-level keys (`side_effect_receivers`) above `[weights]` in every example.
- **Weights may be fractional.** Round with `round2` where scores are summed or subtracted,
  or reports fill with float noise.
- **Thresholds are calibrated for the default weights.** A policy that lowers weights needs
  its own thresholds; do not "fix" a policy by touching the defaults.
- **The SIGNALS JSON is an interface.** Skills and agents parse it. Renaming or removing a
  field breaks them; adding fields is fine.
- **Function matching is by qualified name**, and anonymous functions get `<anon>#n` by
  order. Adding one arrow shifts the rest and produces false deltas. Known weakness — do not
  build on the numbering.
- `ts/src/diff-complexity.mts` still assumes one fixed repo layout (services, layers, spec
  pairing, skipped paths, priority formula). Moving one of these into the policy is welcome;
  adding more hard-coded layout is not.

## Scope

- Not implemented: scoring in Rust, languages other than TypeScript/TSX, the CLI that
  installs skills, publishing to crates.io or npm. `PDR.md` describes intent; check the code
  before you rely on a sentence there.
- `ts/` is being rewritten in Rust and will be deleted. The Rust version must reproduce its
  scores on TypeScript input; until it does, `ts/` is the oracle. Do not add features,
  linting or tooling to `ts/` — only what calibration or the parity check needs.

## Conventions

- Simple English in code, comments, docs and commit messages.
- Code comments explain why, not what.
- Commit only when asked.
