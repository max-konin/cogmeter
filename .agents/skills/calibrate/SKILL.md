---
name: calibrate
description: Compare cogmeter scoring policies on real diffs — how totals, verdicts and the hotspot list move when weights, nesting rules or thresholds change. Use when the user wants to try a weight, pick thresholds for a policy, check what a policy change does to scores, or asks to calibrate.
---

# Calibrate a policy

A policy is good when its hotspots are the functions a reviewer would call hard to read,
and its verdicts sort real changes the way a reviewer would. Numbers alone do not show that:
always look at which functions enter or leave the hotspot list.

## Steps

1. **Pick the diffs.** Ask for a repo and ranges if the user gave none. One range is an
   anecdote: use several — a small fix, a feature, a refactor. A range is `<base> <head>`
   in a local checkout; resolve refs to SHAs first so runs are comparable.
2. **Write each candidate policy** as a TOML file in a scratch directory, not in the repo.
   Only the keys that differ from the defaults. All keys: `cogmeter.example.toml`.
3. **Run the comparison** for each range:
   ```bash
   node ts/src/compare-policies.mts <repo-root> <base-sha> <head-sha> <policy.toml> [more.toml ...]
   ```
   The first row is always the built-in defaults.
4. **Read the hotspot lists, not only the table.** For functions that entered or left the
   list, open the code and say whether a reviewer would agree. A policy that drops every
   hotspot has thresholds calibrated for other weights: propose `thresholds.hotspot` and
   `thresholds.verdict` for it from the scores you see under that policy.
5. **Report** per range: the table, which functions moved in or out and whether that is
   right, and the thresholds you propose. Say how many ranges the conclusion rests on.

## Do not

- Do not change `DEFAULTS`, the Rust `Default` impls or `cogmeter.example.toml` as a result
  of calibration unless the user asks: defaults are a contract (see `AGENTS.md`).
- Do not write `cogmeter.toml` into the scored repo unless the user asks.
