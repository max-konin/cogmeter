## Cognitive complexity

| metric | total | verdict |
|---|---:|:---:|
| Diff complexity (literal changed lines) | 197 | 🟡 M |
| Function-impact Δ (touched functions, NEW − OLD) | +186 | 🟡 M |

Compared `base...main` — 11 files scored, 0 skipped.

<!--NARRATIVE-->

### 📊 Files by impact

| file | status | diff nested | impact Δ | churn | peak | risk | top functions |
|---|:---:|---:|---:|---:|:---:|---|---|
| `src/grown.rs` | M | 78 | +77 | +32/-2 | ⚠️ 1→78 | money | `total` +77 |
| `src/control_flow.rs` | A | 35 | +35 | +64/-0 | — | — | `matches` +11<br>`loops` +9<br>`branches` +8 |
| `src/chains.rs` | A | 22 | +22 | +24/-0 | — | — | `chained` +6<br>`split` +6<br>`nested` +6 |
| `src/macros.rs` | A | 14 | +14 | +37/-0 | — | — | `with_blocks` +7<br>`with_logic` +5<br>`with_calls` +2 |
| `src/names.rs` | A | 14 | +13 | +55/-0 | — | — | `outer` +4<br>`Order::total` +3<br>`free` +1 |
| `src/basics.rs` | A | 13 | +13 | +20/-0 | — | — | `nested` +6<br>`linear` +4<br>`suspended` +3 |
| `src/declarative.rs` | A | 9 | 0 | +12/-0 | — | — | — |
| `src/quirks.rs` | A | 5 | +5 | +38/-0 | — | — | `accessors` +3<br>`typed` +2 |
| `tests/grown.rs` | A | 3 | +3 | +8/-0 | — | money | `totals_an_order` +3 |
| `src/noise.rs` | A | 4 | +4 | +19/-0 | — | — | `load` +2<br>`Service::run` +2 |
| `src/broken.rs` | A | 0 | 0 | +4/-0 | — | — | — |

### Not fully parsed (1)

Broken code, or syntax newer than the parser. Scored on what parsed; the numbers may be off.

- `src/broken.rs`

Thresholds: S < 100 · M < 300 · L < 450 · XL ≥ 450 (nested_ops, summed across files). `peak` = heaviest single function; shown only when it grew sharply (⚠️ old→new) or a new file starts heavy.

<!--SIGNALS {"pr":null,"repo":null,"headSha":null,"base":"base","head":"main","totals":{"diffNested":197,"impact":186,"diffVerdict":"M","impactVerdict":"M","filesScored":11,"filesSkipped":0},"files":[{"path":"src/grown.rs","link":null,"status":"M","diffNested":78,"impactDelta":77,"added":32,"deleted":2,"riskTags":["money"],"priority":117,"readability":{"old":{"peak":1},"new":{"peak":78}},"topFns":[{"name":"total","delta":77,"headNested":78,"link":null}]},{"path":"src/control_flow.rs","link":null,"status":"A","diffNested":35,"impactDelta":35,"added":64,"deleted":0,"riskTags":[],"priority":35,"readability":{"old":null,"new":{"peak":11}},"topFns":[{"name":"matches","delta":11,"headNested":11,"link":null},{"name":"loops","delta":9,"headNested":9,"link":null},{"name":"branches","delta":8,"headNested":8,"link":null}]},{"path":"src/chains.rs","link":null,"status":"A","diffNested":22,"impactDelta":22,"added":24,"deleted":0,"riskTags":[],"priority":22,"readability":{"old":null,"new":{"peak":6}},"topFns":[{"name":"chained","delta":6,"headNested":6,"link":null},{"name":"split","delta":6,"headNested":6,"link":null},{"name":"nested","delta":6,"headNested":6,"link":null}]},{"path":"src/macros.rs","link":null,"status":"A","diffNested":14,"impactDelta":14,"added":37,"deleted":0,"riskTags":[],"priority":14,"readability":{"old":null,"new":{"peak":7}},"topFns":[{"name":"with_blocks","delta":7,"headNested":7,"link":null},{"name":"with_logic","delta":5,"headNested":5,"link":null},{"name":"with_calls","delta":2,"headNested":2,"link":null}]},{"path":"src/names.rs","link":null,"status":"A","diffNested":14,"impactDelta":13,"added":55,"deleted":0,"riskTags":[],"priority":14,"readability":{"old":null,"new":{"peak":4}},"topFns":[{"name":"outer","delta":4,"headNested":4,"link":null},{"name":"Order::total","delta":3,"headNested":3,"link":null},{"name":"free","delta":1,"headNested":1,"link":null}]},{"path":"src/basics.rs","link":null,"status":"A","diffNested":13,"impactDelta":13,"added":20,"deleted":0,"riskTags":[],"priority":13,"readability":{"old":null,"new":{"peak":6}},"topFns":[{"name":"nested","delta":6,"headNested":6,"link":null},{"name":"linear","delta":4,"headNested":4,"link":null},{"name":"suspended","delta":3,"headNested":3,"link":null}]},{"path":"src/declarative.rs","link":null,"status":"A","diffNested":9,"impactDelta":0,"added":12,"deleted":0,"riskTags":[],"priority":9,"readability":{"old":null,"new":null},"topFns":[]},{"path":"src/quirks.rs","link":null,"status":"A","diffNested":5,"impactDelta":5,"added":38,"deleted":0,"riskTags":[],"priority":5,"readability":{"old":null,"new":{"peak":3}},"topFns":[{"name":"accessors","delta":3,"headNested":3,"link":null},{"name":"typed","delta":2,"headNested":2,"link":null}]},{"path":"tests/grown.rs","link":null,"status":"A","diffNested":3,"impactDelta":3,"added":8,"deleted":0,"riskTags":["money"],"priority":5,"readability":{"old":null,"new":{"peak":3}},"topFns":[{"name":"totals_an_order","delta":3,"headNested":3,"link":null}]},{"path":"src/noise.rs","link":null,"status":"A","diffNested":4,"impactDelta":4,"added":19,"deleted":0,"riskTags":[],"priority":4,"readability":{"old":null,"new":{"peak":2}},"topFns":[{"name":"load","delta":2,"headNested":2,"link":null},{"name":"Service::run","delta":2,"headNested":2,"link":null}]},{"path":"src/broken.rs","link":null,"status":"A","diffNested":0,"impactDelta":0,"added":4,"deleted":0,"riskTags":[],"priority":0,"readability":{"old":null,"new":null},"topFns":[],"parseErrors":true}],"reviewFirst":[{"path":"src/grown.rs","link":null,"priority":117,"why":["money path"],"fns":[{"name":"total","delta":77,"headNested":78,"link":null}]},{"path":"src/control_flow.rs","link":null,"priority":35,"why":["new file"],"fns":[{"name":"matches","delta":11,"headNested":11,"link":null},{"name":"loops","delta":9,"headNested":9,"link":null},{"name":"branches","delta":8,"headNested":8,"link":null}]},{"path":"src/chains.rs","link":null,"priority":22,"why":["new file"],"fns":[{"name":"chained","delta":6,"headNested":6,"link":null},{"name":"split","delta":6,"headNested":6,"link":null},{"name":"nested","delta":6,"headNested":6,"link":null}]},{"path":"src/macros.rs","link":null,"priority":14,"why":["new file"],"fns":[{"name":"with_blocks","delta":7,"headNested":7,"link":null},{"name":"with_logic","delta":5,"headNested":5,"link":null},{"name":"with_calls","delta":2,"headNested":2,"link":null}]},{"path":"src/names.rs","link":null,"priority":14,"why":["new file"],"fns":[{"name":"outer","delta":4,"headNested":4,"link":null},{"name":"Order::total","delta":3,"headNested":3,"link":null},{"name":"free","delta":1,"headNested":1,"link":null}]}],"riskFlags":{"pathRisk":[{"path":"src/grown.rs","tags":["money"]},{"path":"tests/grown.rs","tags":["money"]}],"bigRefactor":[],"hotspots":[{"path":"src/grown.rs","fn":"total","delta":77,"headNested":78,"link":null}]}} -->
