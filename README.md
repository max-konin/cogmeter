# cogmeter

Scores how much cognitive complexity a code change adds, per function: not how
complex a file is, but what the diff did to each function it touches. The rules of
the score are a policy that the scored repo owns.

Status: early, not published. Languages: TypeScript (`.ts`, `.tsx`, `.mts`, `.cts`),
JavaScript (`.js`, `.jsx`, `.mjs`, `.cjs`),
Rust (`.rs`), Ruby (`.rb`, `.rake`) and Python (`.py`).

Why it exists, how the metric works and where it is going: [PDR.md](PDR.md).

## Install

```bash
cargo install --path crates/cogmeter
```

One binary, no runtime. It needs `git` on the PATH.

## Use

```bash
# what <head> adds on top of its merge base with <base>
cogmeter diff origin/main HEAD --repo-root /path/to/repo

# the heaviest functions of a repo
cogmeter repo /path/to/repo --top 30 --min 20

# whole-file scores of some files, with their heaviest nodes
cogmeter files /path/to/repo src/a.ts src/b.rs

# one diff under the defaults and under other policies, side by side
cogmeter compare origin/main HEAD light.toml --repo-root /path/to/repo

# check a policy and print it with every default filled in
cogmeter config cogmeter.toml
```

`diff` reads commits, not the working tree: to score uncommitted work, score a
commit that holds it. Test files are left out unless `--include-tests` is passed.
With `--repo owner/name --head-sha <sha>` the report links to GitHub.

## The diff report

Markdown for a person, with a hidden `<!--SIGNALS {json} -->` block for an agent.

- **Diff complexity** — the score of the changed lines.
- **Function impact** — for each function the diff touches, its score at head
  minus its score at the merge base. A new function counts in full, a removed one
  as negative.
- **Verdict** — a size label for each total (S / M / L / XL by default).
- **Files by impact** — a file's totals and its three heaviest functions; files
  are in review order.
- **`peak`** — the heaviest function of a file, before and after.
- **Hotspots** — functions whose score or delta reaches the hotspot threshold.

## How the score works

Every counted node has a category (`branch`, `loop`, `call`, …) and every category
a weight. A weight is multiplied by `1 + depth` when the policy says so. The full
table and the reasons are in [PDR.md](PDR.md); the rules that surprise people:

- A `switch` or `match` is one branch, whatever the number of its cases.
- An `else if` sits at the depth of its first `if`.
- A closure with no name is part of the function around it.
- A top-level constant with no imperative code (a schema, a config object) counts
  as one.
- The score is not Sonar's Cognitive Complexity: by default calls, assignments,
  `await` and `return <value>` count too.

## Policy

Put `cogmeter.toml` in the root of the scored repo, or pass `--config <path>`.
Without a file the defaults apply. An unknown key is an error.

```toml
exclude = ['/migrations/', '/generated/']   # never scored
side_effect_receivers = ["logger", "console"]   # their calls are free

[weights]
call = 0.2          # long linear code costs little
assignment = 0.2

[nesting]
multiply = ["branch", "loop", "exception", "logical"]   # depth multiplies only control flow
```

[cogmeter.example.toml](cogmeter.example.toml) lists every key with its default:

| Key | What it sets |
|---|---|
| `exclude`, `tests` | paths that are never scored; what a test file is |
| `side_effect_receivers` | receivers whose calls do not count |
| `[weights]` | the weight of each category |
| `[nesting]` | which categories depth multiplies; whether callbacks of `map` and the like nest |
| `[thresholds]` | hotspot, heavy file, large refactor |
| `[priority]` | what a heavy file adds to its place in the review order |
| `[[verdict]]` | size labels and their bounds |
| `[[risk]]` | path patterns that tag a file and raise it in the review order |

The default thresholds go with the default weights. Change the weights and the
thresholds have to move too; `cogmeter compare` shows what a policy does to a diff.

## Skills

`skills/complexity` is an agent skill that runs the tool on what was just written
and proposes which functions to split. Copy it into the skills folder of your
agent; a command that installs it is planned.

## Develop

```bash
git config core.hooksPath .githooks   # once per clone: format and lint on commit, tests on push
scripts/check.sh                      # cargo fmt --check, clippy, test
```

| Path | What |
|---|---|
| `crates/cogmeter/` | the crate and the binary |
| `crates/cogmeter/tests/fixtures/` | a small repo per language and what each command prints for it |
| `cogmeter.example.toml` | every policy key with its default; a test keeps the two equal |
| `cogmeter.toml` | the policy this repo scores itself with |
| `skills/` | skills shipped to users |
| `.agents/skills/` | skills for working on this repo |

Conventions for people and agents: [AGENTS.md](AGENTS.md).
