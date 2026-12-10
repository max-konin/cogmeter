---
name: self-score
description: Score the cognitive complexity of cogmeter's own code with the cogmeter binary built from this checkout — the changes of the working tree against a base, and the heaviest functions of the repo — and name the functions worth splitting. Use when the user asks to run cogmeter on itself, to check the complexity of what was just written in this repo, or what to refactor next.
user-invocable: true
---

# Score cogmeter with cogmeter

This repo is its own first user. The binary comes from this checkout, so the scores
are those of the code as it is now, the metric included: after a change to the metric
the numbers move for that reason too. Say which it is.

## Arguments

- **empty** — compare the working tree with `main`.
- **`<base-ref>`** — compare with that ref instead (`HEAD`, `HEAD~3`).

## Steps

Use absolute paths; do not change directory. `<root>` is the output of
`git rev-parse --show-toplevel`, `<git-dir>` of `git rev-parse --absolute-git-dir`.

### 1. Build

```bash
cargo build --release --manifest-path <root>/Cargo.toml
```

The binary is `<root>/target/release/cogmeter`. If the build fails, stop and show the
error: a score from an older binary is not the score of this code.

### 2. Snapshot the working tree

cogmeter reads files from commits, so uncommitted work needs one. Build it without
touching the index or HEAD:

```bash
cp <git-dir>/index <git-dir>/self-score-index
GIT_INDEX_FILE=<git-dir>/self-score-index git -C <root> add -A -- <root>
GIT_INDEX_FILE=<git-dir>/self-score-index git -C <root> write-tree
git -C <root> commit-tree <tree-sha> -p HEAD -m self-score-snapshot
rm -f <git-dir>/self-score-index
```

`<snapshot-sha>` is the last output: a dangling commit that gc removes. If
`git -C <root> diff --quiet <base> <snapshot-sha>` exits 0 there is no change to
score: skip step 3.

### 3. Score the change

```bash
<root>/target/release/cogmeter diff <base> <snapshot-sha> --repo-root <root>
```

The policy is `<root>/cogmeter.toml`. Read the table and the hidden
`<!--SIGNALS {json} -->` block: `totals`, `files[].topFns[]` (`delta`, `headNested`),
`files[].readability` (`peak`, old and new), `riskFlags.hotspots[]`.

### 4. Score the repo

```bash
<root>/target/release/cogmeter repo <root> --top 15 --min 20
```

`repo` reads the tracked files of the working tree, so a new file shows only after
`git add`. Say so if the change adds one.

### 5. Decide per function

Candidates are the functions at or above the hotspot threshold of the policy: the
hotspots of step 3 and those of step 4. **With no such function there is nothing to
split: say so.** The top of step 4 is then shown for information, with no proposals.
A score under the threshold is not a reason to change code.

Open each candidate and decide:

- **Worth splitting** when a part of it has a result of its own that can be named
  and returned as one value, or when its nesting cannot be read in one pass. Name the
  new functions and what each takes and returns.
- **Leave alone** a function that lists its steps in order (an orchestrator, `main`),
  a table (`match` from node kind to category), a dispatcher with one line per branch,
  a chain of `Option` combinators, and a function that was already split. If the part
  you would cut out has to return a tuple of unrelated values, it is not a step:
  leave it. Say why in one line.
- **A rule of the metric, not the code**, when a plain function scores high: say
  which rule does it. That is a finding about cogmeter, not a refactor.

### 6. Report

In the user's language; identifiers and paths as they are, `path:line` plain.

```markdown
Change against <base>: diff <diffNested> (<verdict>) · impact <±impact> (<verdict>)
Repo: <n> functions at 20 or more, <m> hotspots

Worth splitting: nothing, no function reaches the threshold.
  or
1. `name` — path:line — <score> — <the part with its own result, how to split>

Left alone: `other` (<why>).
Heaviest, for information: `name` <score>, `name` <score>, …
About the metric: <rule and the function that shows it>, or nothing.
```

Change no code here. If the user picks items, apply them, run
`scripts/check.sh`, then repeat steps 1–4 and show before → after for those
functions. A refactor must not move the files in `tests/fixtures/*/expected/`.
