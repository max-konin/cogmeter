# cogmeter — product design record

Design intent. Parts of it are not built yet; `AGENTS.md` says what exists today.

## Problem

A reviewer of a pull request wants to know where the change made the code harder to
read, and by how much. Existing tools answer a different question:

- They score files or functions as they are, not what the change did to them. A 3-line
  edit inside a heavy function and a new heavy function look the same.
- They are noisy on declarative code (schemas, builders, route tables) and on logging.
- They need a server, or work for one language only.
- Their metric is fixed. A team cannot say "long linear code is fine here" or "await is
  not a cost".

cogmeter is a local command-line tool that scores a diff per function, with a policy the
repo controls, and prints the result for a person (markdown) and for an agent (JSON).

## Who uses it

- A reviewer, through an agent skill: "what should I look at in this PR, and which
  functions are worth splitting".
- An author, before pushing: "how much complexity did I just add, and where".
- CI, later: a comment or a gate on the delta, not on the absolute score.

## What it measures

### The score

Every counted syntax node belongs to a **category**. A category has a **weight**. A
category can be **multiplied by depth**: `weight × (1 + nesting depth)`.

| Category | Nodes (TypeScript) |
|---|---|
| `branch` | `if`, ternary, `switch`, `case` |
| `loop` | `for`, `for-in`, `for-of`, `while`, `do` |
| `exception` | `try`, `catch`, `throw` |
| `suspend` | `await`, `yield` |
| `logical` | `&&`, `\|\|`, `??` |
| `assignment` | `=`, `+=`, `-=`, `*=`, `/=`, `++`, `--` |
| `call` | a call that is not awaited and not on a side-effect receiver |
| `return_value` | `return <expr>` |
| `declarative` | a whole top-level declarative initializer, counted once |

Depth grows inside `if`, loops, `try`, `catch`, ternary, `case`, and inside the arguments
of `map` / `filter` / `reduce` / `forEach` and similar. The receiver of such a call stays
at the same depth: `xs.filter(f).map(g)` is a sequence and costs the same as the two calls
on separate lines.

Two noise rules:

- **Side-effect receivers.** Calls on receivers listed in the policy (`logger`, `console`,
  `metrics`…) are not counted. The list is empty by default.
- **Declarative initializers.** A top-level `const x = <expr>` with no imperative code
  inside (a schema builder, a config object) counts as one, whatever its size.

### The default policy is "work × nesting", not Sonar

With default weights every category costs 1 and all are multiplied by depth. That punishes
long linear code — 30 calls in a row score 30 — and it is not Sonar's Cognitive
Complexity, even though it borrows the nesting idea.

| | cogmeter defaults | Sonar Cognitive Complexity |
|---|---|---|
| calls, assignments, `await`, `return x` | +1 × (1 + depth) each | 0 |
| `&&` / `\|\|` / `??` | +1 per operator | +1 per run of the same operator |
| `else`, `else if` | 0 | +1, no nesting increment |
| recursion, labelled `break` / `continue` | 0 | +1 |
| logging calls | not counted | counted as code |
| declarative top-level constants | 1 per constant | counted in full |

On 40 commits of a real TypeScript codebase (260 files), linear categories were about two thirds of
the total: 1416 with defaults, 440 with `call`, `assignment`, `suspend`, `return_value`
set to 0. Whether that part is signal or noise is a team decision, which is why it is a
policy and not a constant.

### Beyond the score

- **Diff complexity** — the score of the literally changed lines.
- **Function-impact delta** — for every function the diff touches, its score at the merge
  base and at the head; the delta is what the change added to that function. A function is
  touched when the diff adds, changes or only deletes a line in it. New functions count in
  full, deleted ones as negative.
- **Readability** per file — `peak` (the heaviest function) and `anonShare` (share of the
  score that lives in anonymous functions). A refactor that moves code into named steps
  raises the total and lowers both; that is an improvement, and the report can say so.
- **Hotspots** — functions whose score or delta reaches `thresholds.hotspot`.
- **Verdicts** — the policy's `[[verdict]]` list: any labels, each with an upper bound;
  S / M / L / XL by default.
- **Review leads** — path-based risk tags,
  changed files with no spec next to them. Leads, not verdicts.

## Why not Sonar

Sonar is the standard and covers about 30 languages, duplication, coverage and security.
It does not replace this tool because:

- It reports a function over a limit, not a per-function delta between two commits. The
  API gives complexity per file, not per function.
- Analysis needs a server. The serverless option (`eslint-plugin-sonarjs`) is JS/TS only.
- No suppression of declarative code or logging, and the metric is not configurable.

Sonar's metric should be available here as one metric among others, so numbers can be
compared with what people already know.

## Target architecture

Four layers, each replaceable on its own.

1. **Language adapters** (tree-sitter and per-language queries). Turn source into a
   language-neutral description: functions (qualified name, line range, anonymous or not)
   and the events inside them (branch, loop, logical run, call with receiver, suspend,
   lambda, `else if`…). A new language is a query file plus a little code for its
   exceptions.
2. **Metrics** as plugins over that description. Planned: the weighted nested score
   (today's), Sonar Cognitive Complexity, cyclomatic, max nesting, parameters, length.
   Standard ones can come from `rust-code-analysis` instead of being rewritten.
   Aggregates (`peak`, `anonShare`, totals) are shared.
3. **Diff layer**, language-independent. Maps functions between base and head, computes
   deltas, restricts scoring to changed lines. Must match anonymous functions by parent
   and body similarity; today's order-based `<anon>#n` gives false deltas when one arrow
   is added.
4. **Policy** — `cogmeter.toml` in the scored repo: enabled metrics, weights, nesting
   rules, side-effect receivers, the declarative rule, thresholds, risk rules, skipped
   paths, what a test file is.

Output stays markdown plus a machine-readable block; the JSON is an interface for skills.

## Why Rust

tree-sitter grammars are ordinary dependencies there, the result is one binary that works
in any repo and in CI with no Node or `node_modules`, parsing is fast enough to score a
whole repo, and `rust-code-analysis` is usable as a library.

## Plan

1. **Settle the metric in TypeScript.** Policy file with weights, nesting, thresholds —
   done. Next: calibrate weights and thresholds on real PRs; move the remaining
   hard-coded repo layout into the policy; fix anonymous-function matching.
2. **Rust core.** Policy parsing, the TypeScript adapter, the weighted metric, the
   reports — done; the TypeScript prototype it was checked against is deleted. Next:
   the neutral description between adapter and metric.
3. **More languages and metrics.** JavaScript, Rust and Ruby first, then Go and Elixir;
   Sonar's metric; the others.
4. **Distribution.** Crate and binary `cogmeter`; an npm package with a CLI that installs
   the agent skills; a GitHub organisation.

## Open questions

- Default weights for 1.0: keep "work × nesting", or make linear categories cheap by
  default? Today's defaults are kept only so existing reports do not change.
- Should depth multiply calls at all, or only control flow?
- How to calibrate thresholds per policy without hand-picking PRs each time.
- One combined score per function, or several metrics side by side with no total?
- What the repo layout section of the policy looks like for a repo that is not a
  set of services.

## Names

`cogmeter` was free on crates.io, npm and GitHub on 2026-12-08. The npm organisation name
could not be checked without signing in. Nothing is registered yet.
