---
name: complexity
description: Score the cognitive complexity that the uncommitted or unpushed changes add to the current TypeScript repo with cogmeter, propose how to simplify the heavy functions, and apply only the proposals the user accepts. Use when the user asks to check or reduce the complexity of what was just written, asks whether a function should be split, or types /complexity.
user-invocable: true
---

# Complexity check

The user (or you, earlier in this session) wrote code. You measure how much cognitive complexity it adds, point at the functions worth simplifying, and change code only after the user picks the items. Nothing is committed, nothing is posted.

## Arguments

- **empty** — compare the working tree with `origin/main`.
- **`<base-ref>`** — compare with that ref instead (`origin/develop`, `HEAD~3`).

## Paths

- cogmeter: `<cogmeter>` is the checkout of the cogmeter repository; the scripts are in `<cogmeter>/ts/src/`. If `<cogmeter>/ts/node_modules` is missing, run `pnpm -C <cogmeter>/ts install --ignore-workspace` once.
- Repo: the current directory. Do not change directory. Run `git rev-parse --show-toplevel` and `git rev-parse --absolute-git-dir` first and put the printed paths into the commands below literally.
- Policy: `cogmeter.toml` in the root of the repo, when present, sets the weights and thresholds. Do not create or edit it here.

## Steps

### 1. Snapshot the working tree

The script reads files with `git show <ref>:<path>`, so it needs a commit. Build one from the working tree without touching the index or HEAD:

```bash
git fetch origin main --quiet
cp <git-dir>/index <git-dir>/complexity-index
GIT_INDEX_FILE=<git-dir>/complexity-index git add -A -- <toplevel>
GIT_INDEX_FILE=<git-dir>/complexity-index git write-tree
git commit-tree <tree-sha> -p HEAD -m complexity-snapshot
rm -f <git-dir>/complexity-index
```

`<snapshot-sha>` is the last output. If `git diff --quiet origin/main <snapshot-sha>` exits 0, say there is nothing to score and stop. The snapshot is a dangling commit; gc removes it.

### 2. Score

```bash
node <cogmeter>/ts/src/diff-complexity.mts origin/main <snapshot-sha> --repo-root <toplevel>
```

Read the hidden `<!--SIGNALS {json} -->` block: `totals` (`diffNested`, `impact`, verdicts), `files[].topFns[]` (`delta`, `headNested`), `files[].readability` (`peak`, `anonShare`), `riskFlags.hotspots[]` (functions whose score or delta reaches the hotspot threshold of the policy). Links are null without a pull request; use `path:line` instead.

### 3. Decide per function

Candidates: every hotspot plus the top 5 `topFns` by `delta`, no duplicates. Read each one in the working tree and decide:

- **Propose a change** when the function mixes separate steps (load → decide → write), nests several independent branches, or keeps its main logic in a long anonymous callback (`anonShare` high). Also when a branch can go away: an early return, a lookup table instead of a `switch`, a guard moved to the one place all callers pass through.
- **Do not propose** for large factories with many small closures, declarative builders and schemas, flat `switch` mappers, or when the split only moves code without naming a real step. Say so in one line.

A proposal names the new functions or the removed branch, in the naming style of the repo, with short signatures in a code block. It changes structure, not behavior.

### 4. Hand the list to the user

In chat, in the user's language. Identifiers and paths stay as they are. `path:line` plain, repo-relative, no backticks around it.

```markdown
Diff <diffNested> (<verdict>) · Impact <±impact> (<verdict>)

1. `fnName` — path:line — <before → after>, Δ <delta>
   <why it is heavy, one or two sentences>
   ```ts
   <signatures>
   ```
2. …

Left alone: `other` (<why>), `another` (<why>).

Which ones to apply? Numbers, "all" or "none".
```

Then wait. The user picks numbers, drops some, or asks for a different cut of a function: adjust that item and wait again. Do not edit code before the answer.

### 5. Apply and re-measure

Apply only the accepted items. Repeat steps 1–2 and print the new before → after for those functions only. Name the test files that cover the changed functions; do not run them unless the user asks.
