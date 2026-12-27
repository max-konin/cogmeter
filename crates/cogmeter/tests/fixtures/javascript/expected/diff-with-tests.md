## Cognitive complexity

| metric | total | verdict |
|---|---:|:---:|
| Diff complexity (literal changed lines) | 114 | 🟡 M |
| Function-impact Δ (touched functions, NEW − OLD) | +102 | 🟡 M |

Compared `base...main` — 10 files scored, 1 skipped.

<!--NARRATIVE-->

### 📊 Files by impact

| file | status | diff nested | impact Δ | churn | peak | risk | top functions |
|---|:---:|---:|---:|---:|:---:|---|---|
| `src/commonjs.cjs` | A | 30 | +24 | +34/-0 | — | — | `exports.read` +10<br>`module.exports` +6<br>`Queue.prototype.push` +4 |
| `src/quirks.js` | A | 27 | +27 | +46/-0 | 15 | — | `old` +15<br>`chained` +7<br>`noisy` +2 |
| `src/grown.js` | M | 15 | +14 | +12/-1 | ⚠️ 1→15 | money | `total` +14 |
| `src/esm.mjs` | A | 7 | +9 | +12/-0 | — | — | `load` +6<br>`names` +3 |
| `src/names.js` | A | 9 | +6 | +35/-0 | — | — | `#check` +2<br>`handler` +1<br>`create` +1 |
| `src/view.js` | A | 9 | +9 | +16/-0 | — | — | `List` +9 |
| `src/panel.jsx` | A | 7 | +7 | +11/-0 | — | — | `Panel` +7 |
| `__tests__/grown.js` | A | 4 | +3 | +4/-0 | — | money | `it("sums paid items")` +3 |
| `src/broken.js` | A | 3 | +3 | +6/-0 | — | — | `half` +3 |
| `src/declarative.js` | A | 3 | 0 | +12/-0 | — | — | — |

<details><summary>Skipped (1)</summary>

- `src/alias.js` — symbolic link

</details>

### Not fully parsed (1)

Broken code, or syntax newer than the parser. Scored on what parsed; the numbers may be off.

- `src/broken.js`

Thresholds: S < 100 · M < 300 · L < 450 · XL ≥ 450 (nested_ops, summed across files). `peak` = heaviest single function; shown only when it grew sharply (⚠️ old→new) or a new file starts heavy.

<!--SIGNALS {"pr":null,"repo":null,"headSha":null,"base":"base","head":"main","totals":{"diffNested":114,"impact":102,"diffVerdict":"M","impactVerdict":"M","filesScored":10,"filesSkipped":1},"files":[{"path":"src/commonjs.cjs","link":null,"status":"A","diffNested":30,"impactDelta":24,"added":34,"deleted":0,"riskTags":[],"priority":30,"readability":{"old":null,"new":{"peak":10}},"topFns":[{"name":"exports.read","delta":10,"headNested":10,"link":null},{"name":"module.exports","delta":6,"headNested":6,"link":null},{"name":"Queue.prototype.push","delta":4,"headNested":4,"link":null}]},{"path":"src/quirks.js","link":null,"status":"A","diffNested":27,"impactDelta":27,"added":46,"deleted":0,"riskTags":[],"priority":27,"readability":{"old":null,"new":{"peak":15}},"topFns":[{"name":"old","delta":15,"headNested":15,"link":null},{"name":"chained","delta":7,"headNested":7,"link":null},{"name":"noisy","delta":2,"headNested":2,"link":null}]},{"path":"src/grown.js","link":null,"status":"M","diffNested":15,"impactDelta":14,"added":12,"deleted":1,"riskTags":["money"],"priority":23,"readability":{"old":{"peak":1},"new":{"peak":15}},"topFns":[{"name":"total","delta":14,"headNested":15,"link":null}]},{"path":"src/esm.mjs","link":null,"status":"A","diffNested":7,"impactDelta":9,"added":12,"deleted":0,"riskTags":[],"priority":9,"readability":{"old":null,"new":{"peak":6}},"topFns":[{"name":"load","delta":6,"headNested":6,"link":null},{"name":"names","delta":3,"headNested":3,"link":null}]},{"path":"src/names.js","link":null,"status":"A","diffNested":9,"impactDelta":6,"added":35,"deleted":0,"riskTags":[],"priority":9,"readability":{"old":null,"new":{"peak":2}},"topFns":[{"name":"#check","delta":2,"headNested":2,"link":null},{"name":"handler","delta":1,"headNested":1,"link":null},{"name":"create","delta":1,"headNested":1,"link":null}]},{"path":"src/view.js","link":null,"status":"A","diffNested":9,"impactDelta":9,"added":16,"deleted":0,"riskTags":[],"priority":9,"readability":{"old":null,"new":{"peak":9}},"topFns":[{"name":"List","delta":9,"headNested":9,"link":null}]},{"path":"src/panel.jsx","link":null,"status":"A","diffNested":7,"impactDelta":7,"added":11,"deleted":0,"riskTags":[],"priority":7,"readability":{"old":null,"new":{"peak":7}},"topFns":[{"name":"Panel","delta":7,"headNested":7,"link":null}]},{"path":"__tests__/grown.js","link":null,"status":"A","diffNested":4,"impactDelta":3,"added":4,"deleted":0,"riskTags":["money"],"priority":6,"readability":{"old":null,"new":{"peak":3}},"topFns":[{"name":"it(\"sums paid items\")","delta":3,"headNested":3,"link":null}]},{"path":"src/broken.js","link":null,"status":"A","diffNested":3,"impactDelta":3,"added":6,"deleted":0,"riskTags":[],"priority":3,"readability":{"old":null,"new":{"peak":3}},"topFns":[{"name":"half","delta":3,"headNested":3,"link":null}],"parseErrors":true},{"path":"src/declarative.js","link":null,"status":"A","diffNested":3,"impactDelta":0,"added":12,"deleted":0,"riskTags":[],"priority":3,"readability":{"old":null,"new":null},"topFns":[]}],"reviewFirst":[{"path":"src/commonjs.cjs","link":null,"priority":30,"why":["new file"],"fns":[{"name":"exports.read","delta":10,"headNested":10,"link":null},{"name":"module.exports","delta":6,"headNested":6,"link":null},{"name":"Queue.prototype.push","delta":4,"headNested":4,"link":null}]},{"path":"src/quirks.js","link":null,"priority":27,"why":["new file"],"fns":[{"name":"old","delta":15,"headNested":15,"link":null},{"name":"chained","delta":7,"headNested":7,"link":null},{"name":"noisy","delta":2,"headNested":2,"link":null}]},{"path":"src/grown.js","link":null,"priority":23,"why":["money path"],"fns":[{"name":"total","delta":14,"headNested":15,"link":null}]},{"path":"src/esm.mjs","link":null,"priority":9,"why":["new file"],"fns":[{"name":"load","delta":6,"headNested":6,"link":null},{"name":"names","delta":3,"headNested":3,"link":null}]},{"path":"src/names.js","link":null,"priority":9,"why":["new file"],"fns":[{"name":"#check","delta":2,"headNested":2,"link":null},{"name":"handler","delta":1,"headNested":1,"link":null},{"name":"create","delta":1,"headNested":1,"link":null}]}],"riskFlags":{"pathRisk":[{"path":"src/grown.js","tags":["money"]},{"path":"__tests__/grown.js","tags":["money"]}],"bigRefactor":[],"hotspots":[]}} -->
