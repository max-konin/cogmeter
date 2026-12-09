# cogmeter

Configurable cognitive-complexity metrics for code changes: how much harder a diff
makes each function to read, not only how complex the file is.

Status: early. TypeScript only (`.ts`, `.tsx`, `.mts`, `.cts`).

Why it exists, how the metric works and where it is going: [PDR.md](PDR.md).

## Layout

| Path | What |
|---|---|
| `crates/cogmeter/` | Rust crate and binary on tree-sitter. Target: the same metrics for many languages. |
| `cogmeter.example.toml` | Every policy key with its default value. A test keeps it equal to the defaults. |
| `skills/` | Agent skills that use the tool. A CLI that installs them is planned. |

## Use

```bash
cargo install --path crates/cogmeter

# what <head> adds on top of the merge base with <base>
cogmeter diff origin/main HEAD --repo-root /path/to/repo

# the heaviest functions of a repo
cogmeter repo /path/to/repo --top 30

# one diff under several policies, defaults first
cogmeter compare origin/main HEAD light.toml --repo-root /path/to/repo
```

The diff report is markdown with a hidden `<!--SIGNALS {json} -->` block for agents:
per-function deltas, hotspots, readability (`peak`, `anonShare`), risk flags.

## Policy

Put `cogmeter.toml` in the root of the scored repo, or pass `--config <path>`.
Without a file the defaults apply. Unknown keys are errors.

```toml
[weights]
call = 0.2          # long linear code costs little
assignment = 0.2

[nesting]
multiply = ["branch", "loop", "exception", "logical"]   # depth multiplies only control flow
```

See `cogmeter.example.toml` for all keys: weights per category, which categories
depth multiplies, side-effect receivers that are not counted, the size verdicts (your
own labels and bounds, S / M / L / XL by default), the hotspot threshold, path-based
risk tags.

Thresholds were calibrated with the default weights. Change the weights and the
thresholds have to move too.

## Develop

```bash
git config core.hooksPath .githooks   # once per clone: format + lint on commit, tests on push
scripts/check.sh                      # cargo fmt --check, clippy, test
cargo run -- config cogmeter.example.toml   # validate and print a policy
```

Conventions for people and agents: [AGENTS.md](AGENTS.md).

## Not configurable yet

The review priority formula in `report/file.rs`. Which paths are skipped and what
a test file is are policy keys: `exclude` and `tests`.
