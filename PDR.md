# cogmeter — product design record

Design intent: the problem, the model, the target and the plan. Parts of it are not
built yet; each section says what exists. `AGENTS.md` has the rules for working on
the code.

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

## Scope

cogmeter measures how hard code is to read, and what a change did to that. It does
not answer, on purpose:

- **Is the change tested?** Coverage is measured by running tests. A flag that paired
  a source with a test by file name was removed.
- **What does the change reach?** Who consumes a changed export is dependency
  analysis. It was removed too.
- **What does a path mean in this repo?** Layers, services and generated folders are
  conventions of one repo. The policy says which paths to skip, what a test file is
  and which paths carry risk; the code knows no folder name.

## What it measures

### The score

Every counted syntax node belongs to a **category**. A category has a **weight**. A
category can be **multiplied by depth**: `weight × (1 + nesting depth)`.

| Category | TypeScript | Rust | Ruby | Python |
|---|---|---|---|---|
| `branch` | `if`, ternary, `switch` | `if`, `match`, `let … else` | `if`, `unless`, `elsif`, ternary, `case` | `if`, `elif`, `x if c else y`, `match`, the `if` of a comprehension |
| `loop` | `for`, `for-in`, `for-of`, `while`, `do` | `for`, `while`, `loop` | `while`, `until`, `for`, `loop do` | `for`, `while`, a comprehension |
| `exception` | `try`, `catch`, `throw` | `try` block | `begin` with a `rescue`, `rescue`, `raise` | `try`, `except`, `raise` |
| `suspend` | `await`, `yield` | `.await`, `yield` | — | `await`, `yield` |
| `logical` | `&&`, `\|\|`, `??` | `&&`, `\|\|` | `&&`, `\|\|`, `and`, `or` | `and`, `or` |
| `assignment` | `=`, `+=`, `-=`, `*=`, `/=`, `++`, `--` | `=`, `+=`, `-=`, `*=`, `/=` | `=`, `+=`, `-=`, `*=`, `/=` | `=`, `+=`, `-=`, `*=`, `/=`, `:=` |
| `call` | a call that is not awaited | the same; a macro is one call | a call with arguments or a block; `yield` | a call that is not awaited or raised |
| `return_value` | `return <expr>` | `return <expr>` | `return <expr>` | `return <expr>` |
| `declarative` | a top-level `const` with no imperative code, once | a `const` or `static` of that kind, once | a constant of that kind, also in a class body, once | an assignment of that kind in a module or a class body, once |

Depth grows inside `if`, loops, `try`, `catch`, ternary, the cases of a `switch` or
`match`, and inside the arguments of `map` / `filter` / `reduce` and similar. The
receiver of such a call stays at the same depth: `xs.filter(f).map(g)` is a sequence and
costs the same as the two calls on separate lines.

Rules that hold for every language:

- **A `switch` or `match` is one branch**, whatever the number of its cases: a list of
  cases is read as a table. What a case holds sits one level deeper.
- **An `else if` is not nesting.** A chain is read top to bottom, so each `if` of it
  sits at the depth of the first.
- **A closure with no name is part of the function around it.** Only a function with a
  name is scored on its own. One with no name at the top of a file is named by the code
  it is written in (`it("works")`, `app.get("/users")`).
- **Side-effect receivers.** Calls on receivers listed in the policy (`logger`,
  `console`, `metrics`…) are not counted. The list is empty by default.
- **Declarative initializers.** A top-level constant with no imperative code inside (a
  schema builder, a config object) counts as one, whatever its size.

Rules of one language live in its adapter. Rust: `?` is free; `Some(x)` and other
tuple constructors are not calls; a method called with no arguments (`xs.iter()`) is
not a call; what a macro holds is read as tokens, since the grammar has no tree for it;
code under `#[cfg(test)]` is never scored. TypeScript: a `.d.ts` file is not scored. Ruby: a method called on a receiver with
no arguments and no block (`order.total`) is not a call, unless its name ends in `!`;
`yield` is a call; a method
is named `Order#total` or `Order.find`. Python: a comprehension is one loop and
nests what it holds; `with` is free; a raised exception is only the `raise`.

### The default policy is "work × nesting", not Sonar

With default weights every category costs 1 and all are multiplied by depth. That punishes
long linear code — 30 calls in a row score 30 — and it is not Sonar's Cognitive
Complexity. In control flow the two mostly agree; the difference is what else counts.

| | cogmeter defaults | Sonar Cognitive Complexity |
|---|---|---|
| calls, assignments, `await`, `return x` | +1 × (1 + depth) each | 0 |
| nesting | multiplies every category | adds to control flow only |
| `switch` / `match` | one branch | one branch |
| `else if` | a branch at the depth of its `if` | +1, no nesting increment |
| `else` | 0 | +1 |
| `&&` / `\|\|` / `??` | +1 per operator | +1 per run of the same operator |
| recursion, labelled `break` / `continue` | 0 | +1 |
| logging calls | not counted when the policy lists them | no calls are counted |
| declarative top-level constants | 1 per constant | counted in full |

On 40 commits of a real TypeScript codebase (260 files), linear categories were about two
thirds of the total: 1416 with defaults, 440 with `call`, `assignment`, `suspend`,
`return_value` set to 0. The numbers are from before the rules for closures, `else if`
and `switch` changed; the share is the point. Whether that part is signal or noise is a
team decision, which is why it is a policy and not a constant.

### Beyond the score

- **Diff complexity** — the score of the literally changed lines.
- **Function-impact delta** — for every function the diff touches, its score at the merge
  base and at the head; the delta is what the change added to that function. A function is
  touched when the diff adds, changes or only deletes a line in it. New functions count in
  full, deleted ones as negative.
- **Readability** per file — `peak`, the heaviest function. A refactor that moves
  callbacks into named steps may raise the total and lowers `peak`; that is an
  improvement, and the report can say so.
- **Hotspots** — functions whose score or delta reaches `thresholds.hotspot`.
- **Verdicts** — the policy's `[[verdict]]` list: any labels, each with an upper bound;
  S / M / L / XL by default.
- **Review order** — the larger of a file's two scores, raised by the risk tags of its
  path and by a heavy impact. The numbers are policy keys. A lead, not a verdict.

## Why not Sonar

Sonar is the standard and covers about 30 languages, duplication, coverage and security.
It does not replace this tool because:

- It reports a function over a limit, not a per-function delta between two commits. The
  API gives complexity per file, not per function.
- Analysis needs a server. The serverless option (`eslint-plugin-sonarjs`) is JS/TS only.
- No suppression of declarative code or logging, and the metric is not configurable.

What is cogmeter's own is the unit (a change, not a state), the policy and the output
for agents. The formula is the part that is hardest to defend, and where its rules for
control flow were changed they moved towards Sonar's. So Sonar's metric should be
available here as one metric among others: numbers can then be compared with what
people already know, and the two formulas with each other.

## Architecture

Four layers, each replaceable on its own. Today layers 1 and 2 are one: an adapter
maps the nodes of its grammar straight to the categories of the one metric.

1. **Language adapters** (tree-sitter). Target: turn source into a language-neutral
   description — functions (qualified name, line range) and the events inside them
   (branch, loop, logical run, call with receiver, suspend, closure, `else if`…). Today:
   the `Language` trait, asked node by node; TypeScript, Rust, Ruby and Python implement it.
2. **Metrics** as plugins over that description. Today: the weighted nested score.
   Planned: Sonar Cognitive Complexity, cyclomatic, max nesting, parameters, length.
   Standard ones can come from `rust-code-analysis` instead of being rewritten.
   Aggregates (`peak`, totals) are shared.
3. **Diff layer**, language-independent: maps functions between base and head by
   qualified name, computes deltas, restricts scoring to changed lines. Built. It reads
   the whole diff with one `git diff` and one `git cat-file`. Weak spot: two functions
   with no name and the same line of code are told apart by order.
4. **Policy** — `cogmeter.toml` in the scored repo: weights, nesting rules, side-effect
   receivers, thresholds, verdicts, the review order, risk rules, skipped paths, what a
   test file is. Built; enabled metrics will be added with layer 2.

Output is markdown plus a machine-readable block; the JSON is an interface for skills.
It has no version yet, and fields were removed from it more than once.

## Why Rust

tree-sitter grammars are ordinary dependencies there, the result is one binary that works
in any repo and in CI with no Node or `node_modules`, parsing is fast enough to score a
whole repo (5000 files in a fraction of a second), and `rust-code-analysis` is usable as
a library.

## Plan

Done: the policy file; the Rust core with the diff, repo, files and compare reports;
the TypeScript, Rust, Ruby and Python adapters; paths and the review order in the policy; names for
functions that have none.

Next, in order:

1. **Calibrate.** The rules for closures, `else if`, `switch` and macros changed after
   the thresholds were picked. Pick the hotspot threshold and the verdict bounds again
   on real pull requests, for TypeScript and for Rust.
2. **Try the Rust adapter on code that is not this repo.** It has seen one small
   codebase of one style.
3. **Make the signals an interface.** A version field, and a list of what a consumer
   may rely on.
4. **Sonar's metric next to the own one** (layers 1 and 2), and a comparison of how the
   two rank the same functions.
5. **More languages.** JavaScript first, then Go and Elixir.
6. **Distribution.** CI for this repo; crate and binary `cogmeter`; an npm package with
   a CLI that installs the agent skills; a GitHub organisation.

## Open questions

- Default weights for 1.0: keep "work × nesting", or make linear categories cheap by
  default? Today's defaults are kept only so existing reports do not change.
- Should depth multiply calls at all, or only control flow?
- How to calibrate thresholds per policy without hand-picking PRs each time.
- One combined score per function, or several metrics side by side with no total?
- Does the own formula rank functions better than Sonar's, or only differently?
- How far to read a macro: tokens are a guess, and a macro with its own syntax
  (`select!`, `html!`) is read worse than one that takes plain expressions.

## Names

`cogmeter` was free on crates.io, npm and GitHub on 2026-12-08. The npm organisation name
could not be checked without signing in. Nothing is registered yet.
