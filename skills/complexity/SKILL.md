---
name: complexity
description: Score the cognitive complexity that the uncommitted or unpushed changes add to the current repo with cogmeter, propose how to simplify the heavy functions, and apply only the proposals the user accepts. Use when the user asks to check or reduce the complexity of what was just written, asks whether a function should be split, or types /complexity.
user-invocable: true
---

# Complexity check

The user (or you, earlier in this session) wrote code. You measure how much cognitive complexity it adds, point at the functions worth simplifying, and change code only after the user picks the items. Nothing is committed, nothing is posted.

## Arguments

- **empty** — compare the working tree with the default branch of the remote.
- **`<base-ref>`** — compare with that ref instead (`origin/develop`, `HEAD~3`).

## Paths

- cogmeter: the `cogmeter` binary on `PATH`. If it is missing, stop and tell the user to run `cargo install --path crates/cogmeter` in a checkout of the cogmeter repository.
- Repo: the current directory. Do not change directory. Run `git rev-parse --show-toplevel` and `git rev-parse --absolute-git-dir` first and put the printed paths into the commands below literally.
- Policy: `cogmeter.toml` in the root of the repo, when present, sets the weights and thresholds. Do not create or edit it here.

## Steps

### 1. Find the base

With an argument, `<base>` is that ref. Without one, ask git for the default branch
of the remote; do not assume its name:

```bash
git symbolic-ref --quiet --short refs/remotes/origin/HEAD
```

It prints `origin/main`, `origin/master` or another name: that is `<base>`. If it
prints nothing (no remote, or the remote's HEAD is not recorded), ask the user which
ref to compare with and stop until they answer.

When `<base>` is `origin/<branch>`, bring it up to date; skip this for a local ref:

```bash
git fetch origin <branch> --quiet
```

If the fetch fails (offline), go on with the local copy of the ref and say so.

### 2. Snapshot the working tree

cogmeter reads files from commits, so it needs one. Build one from the working tree without touching the index or HEAD:

```bash
cp <git-dir>/index <git-dir>/complexity-index
GIT_INDEX_FILE=<git-dir>/complexity-index git add -A -- <toplevel>
GIT_INDEX_FILE=<git-dir>/complexity-index git write-tree
git commit-tree <tree-sha> -p HEAD -m complexity-snapshot
rm -f <git-dir>/complexity-index
```

`<snapshot-sha>` is the last output. If `git diff --quiet <base> <snapshot-sha>` exits 0, say there is nothing to score and stop. The snapshot is a dangling commit; gc removes it.

### 3. Score

```bash
cogmeter diff <base> <snapshot-sha> --repo-root <toplevel>
```

Read the hidden `<!--SIGNALS {json} -->` block: `totals` (`diffNested`, `impact`, verdicts), `files[].topFns[]` (`delta`, `headNested`), `files[].readability` (`peak`: the heaviest function, old and new), `riskFlags.hotspots[]` (functions whose score or delta reaches the hotspot threshold of the policy). Links are null without a pull request; use `path:line` instead.

### 4. Decide per function

Candidates are the functions in `riskFlags.hotspots[]`: those whose score or delta
reaches the hotspot threshold of the policy. **With no hotspot there is nothing to
simplify: say so**, show the totals and the three heaviest `topFns` for information,
and stop. A score under the threshold is not a reason to change code.

Read each candidate in the working tree and decide:

- **Propose a change** when a part of the function has a result of its own that can be named and returned as one value, when its nesting cannot be read in one pass, or when it keeps its main logic in a long callback with no name. Also when a branch can go away: an early return, a lookup table instead of a chain of conditions, a guard moved to the one place all callers pass through.
- **Do not propose** for a function that lists its steps in order (an orchestrator), a flat `switch` or `match` mapper, a declarative builder or schema, or a function that was already split. If the part you would cut out has to return several unrelated values, it is not a step: leave it. A split that only moves code without naming a real step is not an improvement, whatever the number says. Say why in one line.

A proposal names the new functions or the removed branch, in the naming style of the repo, with short signatures in a code block. It changes structure, not behavior.

### 5. Hand the list to the user

In chat, in the user's language. Identifiers and paths stay as they are. `path:line` plain, repo-relative, no backticks around it.

```markdown
Diff <diffNested> (<verdict>) · Impact <±impact> (<verdict>)

1. `fnName` — path:line — <before → after>, Δ <delta>
   <why it is heavy, one or two sentences>
   ```<language of the file>
   <signatures>
   ```
2. …

Left alone: `other` (<why>), `another` (<why>).

Which ones to apply? Numbers, "all" or "none".
```

With no hotspot the whole answer is:

```markdown
Diff <diffNested> (<verdict>) · Impact <±impact> (<verdict>)

Nothing to simplify: no function reaches the hotspot threshold of the policy.
Heaviest: `fnName` <headNested>, `other` <headNested>, `another` <headNested>.
```

Then wait. The user picks numbers, drops some, or asks for a different cut of a function: adjust that item and wait again. Do not edit code before the answer.

### 6. Apply and re-measure

Apply only the accepted items. Repeat steps 2–3 and print the new before → after for those functions only. Name the test files that cover the changed functions; do not run them unless the user asks.
