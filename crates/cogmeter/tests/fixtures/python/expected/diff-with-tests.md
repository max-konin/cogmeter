## Cognitive complexity

| metric | total | verdict |
|---|---:|:---:|
| Diff complexity (literal changed lines) | 245 | 🟡 M |
| Function-impact Δ (touched functions, NEW − OLD) | +227 | 🟡 M |

Compared `base...main` — 11 files scored, 0 skipped.

<!--NARRATIVE-->

### 📊 Files by impact

| file | status | diff nested | impact Δ | churn | peak | risk | top functions |
|---|:---:|---:|---:|---:|:---:|---|---|
| `src/grown.py` | M | 79 | +77 | +22/-2 | ⚠️ 2→79 | money | `total` +77 |
| `src/control_flow.py` | A | 57 | +57 | +56/-0 | — | — | `cases` +13<br>`short` +12<br>`guarded` +11 |
| `src/chains.py` | A | 30 | +30 | +25/-0 | — | — | `nested` +10<br>`filtered` +8<br>`argument` +5 |
| `src/quirks.py` | A | 23 | +23 | +25/-0 | — | — | `walrus` +10<br>`typed` +7<br>`paid` +6 |
| `src/names.py` | A | 18 | +17 | +36/-0 | — | — | `Order.total` +5<br>`outer` +4<br>`Order.find` +2 |
| `src/basics.py` | A | 15 | +15 | +18/-0 | — | — | `nested` +6<br>`suspended` +5<br>`linear` +4 |
| `src/declarative.py` | A | 10 | 0 | +15/-0 | — | — | — |
| `tests/test_grown.py` | A | 4 | +4 | +5/-0 | — | money | `test_totals_an_order` +4 |
| `src/callbacks.py` | A | 5 | 0 | +7/-0 | — | — | — |
| `src/noise.py` | A | 4 | +4 | +18/-0 | — | — | `load` +2<br>`Service.run` +2 |
| `src/broken.py` | A | 0 | 0 | +3/-0 | — | — | — |

### Not fully parsed (1)

Broken code, or syntax newer than the parser. Scored on what parsed; the numbers may be off.

- `src/broken.py`

Thresholds: S < 100 · M < 300 · L < 450 · XL ≥ 450 (nested_ops, summed across files). `peak` = heaviest single function; shown only when it grew sharply (⚠️ old→new) or a new file starts heavy.

<!--SIGNALS {"pr":null,"repo":null,"headSha":null,"base":"base","head":"main","totals":{"diffNested":245,"impact":227,"diffVerdict":"M","impactVerdict":"M","filesScored":11,"filesSkipped":0},"files":[{"path":"src/grown.py","link":null,"status":"M","diffNested":79,"impactDelta":77,"added":22,"deleted":2,"riskTags":["money"],"priority":119,"readability":{"old":{"peak":2},"new":{"peak":79}},"topFns":[{"name":"total","delta":77,"headNested":79,"link":null}]},{"path":"src/control_flow.py","link":null,"status":"A","diffNested":57,"impactDelta":57,"added":56,"deleted":0,"riskTags":[],"priority":57,"readability":{"old":null,"new":{"peak":13}},"topFns":[{"name":"cases","delta":13,"headNested":13,"link":null},{"name":"short","delta":12,"headNested":12,"link":null},{"name":"guarded","delta":11,"headNested":11,"link":null}]},{"path":"src/chains.py","link":null,"status":"A","diffNested":30,"impactDelta":30,"added":25,"deleted":0,"riskTags":[],"priority":30,"readability":{"old":null,"new":{"peak":10}},"topFns":[{"name":"nested","delta":10,"headNested":10,"link":null},{"name":"filtered","delta":8,"headNested":8,"link":null},{"name":"argument","delta":5,"headNested":5,"link":null}]},{"path":"src/quirks.py","link":null,"status":"A","diffNested":23,"impactDelta":23,"added":25,"deleted":0,"riskTags":[],"priority":23,"readability":{"old":null,"new":{"peak":10}},"topFns":[{"name":"walrus","delta":10,"headNested":10,"link":null},{"name":"typed","delta":7,"headNested":7,"link":null},{"name":"paid","delta":6,"headNested":6,"link":null}]},{"path":"src/names.py","link":null,"status":"A","diffNested":18,"impactDelta":17,"added":36,"deleted":0,"riskTags":[],"priority":18,"readability":{"old":null,"new":{"peak":5}},"topFns":[{"name":"Order.total","delta":5,"headNested":5,"link":null},{"name":"outer","delta":4,"headNested":4,"link":null},{"name":"Order.find","delta":2,"headNested":2,"link":null}]},{"path":"src/basics.py","link":null,"status":"A","diffNested":15,"impactDelta":15,"added":18,"deleted":0,"riskTags":[],"priority":15,"readability":{"old":null,"new":{"peak":6}},"topFns":[{"name":"nested","delta":6,"headNested":6,"link":null},{"name":"suspended","delta":5,"headNested":5,"link":null},{"name":"linear","delta":4,"headNested":4,"link":null}]},{"path":"src/declarative.py","link":null,"status":"A","diffNested":10,"impactDelta":0,"added":15,"deleted":0,"riskTags":[],"priority":10,"readability":{"old":null,"new":null},"topFns":[]},{"path":"tests/test_grown.py","link":null,"status":"A","diffNested":4,"impactDelta":4,"added":5,"deleted":0,"riskTags":["money"],"priority":6,"readability":{"old":null,"new":{"peak":4}},"topFns":[{"name":"test_totals_an_order","delta":4,"headNested":4,"link":null}]},{"path":"src/callbacks.py","link":null,"status":"A","diffNested":5,"impactDelta":0,"added":7,"deleted":0,"riskTags":[],"priority":5,"readability":{"old":null,"new":null},"topFns":[]},{"path":"src/noise.py","link":null,"status":"A","diffNested":4,"impactDelta":4,"added":18,"deleted":0,"riskTags":[],"priority":4,"readability":{"old":null,"new":{"peak":2}},"topFns":[{"name":"load","delta":2,"headNested":2,"link":null},{"name":"Service.run","delta":2,"headNested":2,"link":null}]},{"path":"src/broken.py","link":null,"status":"A","diffNested":0,"impactDelta":0,"added":3,"deleted":0,"riskTags":[],"priority":0,"readability":{"old":null,"new":null},"topFns":[],"parseErrors":true}],"reviewFirst":[{"path":"src/grown.py","link":null,"priority":119,"why":["money path"],"fns":[{"name":"total","delta":77,"headNested":79,"link":null}]},{"path":"src/control_flow.py","link":null,"priority":57,"why":["new file"],"fns":[{"name":"cases","delta":13,"headNested":13,"link":null},{"name":"short","delta":12,"headNested":12,"link":null},{"name":"guarded","delta":11,"headNested":11,"link":null}]},{"path":"src/chains.py","link":null,"priority":30,"why":["new file"],"fns":[{"name":"nested","delta":10,"headNested":10,"link":null},{"name":"filtered","delta":8,"headNested":8,"link":null},{"name":"argument","delta":5,"headNested":5,"link":null}]},{"path":"src/quirks.py","link":null,"priority":23,"why":["new file"],"fns":[{"name":"walrus","delta":10,"headNested":10,"link":null},{"name":"typed","delta":7,"headNested":7,"link":null},{"name":"paid","delta":6,"headNested":6,"link":null}]},{"path":"src/names.py","link":null,"priority":18,"why":["new file"],"fns":[{"name":"Order.total","delta":5,"headNested":5,"link":null},{"name":"outer","delta":4,"headNested":4,"link":null},{"name":"Order.find","delta":2,"headNested":2,"link":null}]}],"riskFlags":{"pathRisk":[{"path":"src/grown.py","tags":["money"]},{"path":"tests/test_grown.py","tags":["money"]}],"bigRefactor":[],"hotspots":[{"path":"src/grown.py","fn":"total","delta":77,"headNested":79,"link":null}]}} -->
