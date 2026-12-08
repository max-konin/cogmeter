# cogmeter

Configurable cognitive-complexity metrics for code changes: how much harder a diff
makes each function to read, not only how complex the file is.

Status: early. The TypeScript implementation in `ts/` works and is the reference.
The Rust crate in `crates/cogmeter` only reads the policy file so far.

Why it exists, how the metric works and where it is going: [PDR.md](PDR.md).

## Layout

| Path | What |
|---|---|
| `ts/` | Reference implementation for TypeScript/TSX (ts-morph). |
| `crates/cogmeter/` | Rust crate and binary. Target: the same metrics for many languages on tree-sitter. |
| `cogmeter.example.toml` | Every policy key with its default value. Both implementations test against it. |
| `skills/` | Agent skills that use the tool. A CLI that installs them is planned. |

## Use (TypeScript)

```bash
pnpm -C ts install --ignore-workspace

# what <head> adds on top of the merge base with <base>
node ts/src/diff-complexity.mts origin/main HEAD --repo-root /path/to/repo

# the heaviest functions of a repo
node ts/src/repo-complexity.mts /path/to/repo --top 30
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
depth multiplies, side-effect receivers that are not counted, verdict and hotspot
thresholds, path-based risk tags.

Thresholds were calibrated with the default weights. Change the weights and the
thresholds have to move too.

## Develop

```bash
git config core.hooksPath .githooks   # once per clone: format + lint on commit, tests on push
scripts/check.sh                      # cargo fmt --check, clippy, test
cargo run -- config cogmeter.example.toml   # validate and print a policy
pnpm -C ts test                       # only when you touch ts/
```

Conventions for people and agents: [AGENTS.md](AGENTS.md).

## Not configurable yet

In `ts/src/diff-complexity.mts` and `ts/src/lib.mts`: which files are skipped, the
service/layer layout, spec-file pairing, the priority formula. They still assume
one fixed repo layout.
