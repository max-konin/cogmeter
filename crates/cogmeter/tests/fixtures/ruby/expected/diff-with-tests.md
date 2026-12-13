## Cognitive complexity

| metric | total | verdict |
|---|---:|:---:|
| Diff complexity (literal changed lines) | 249 | 🟡 M |
| Function-impact Δ (touched functions, NEW − OLD) | +234 | 🟡 M |

Compared `base...main` — 11 files scored, 0 skipped.

<!--NARRATIVE-->

### 📊 Files by impact

| file | status | diff nested | impact Δ | churn | peak | risk | top functions |
|---|:---:|---:|---:|---:|:---:|---|---|
| `src/grown.rb` | M | 79 | +78 | +29/-2 | ⚠️ 1→79 | money | `total` +78 |
| `src/control_flow.rb` | A | 61 | +61 | +79/-0 | — | — | `loops` +14<br>`cases` +10<br>`guarded` +10 |
| `src/chains.rb` | A | 25 | +25 | +27/-0 | — | — | `split` +7<br>`chained` +6<br>`nested` +6 |
| `src/quirks.rb` | A | 21 | +21 | +35/-0 | — | — | `each_paid` +9<br>`suffixes` +6<br>`accessors` +5 |
| `src/callbacks.rb` | A | 15 | +10 | +26/-0 | — | — | `describe "total"` +5<br>`get "/users"` +1<br>`task :cleanup` +1 |
| `src/names.rb` | A | 15 | +15 | +42/-0 | — | — | `Order#total` +4<br>`outer` +4<br>`free` +1 |
| `spec/grown_spec.rb` | A | 9 | +8 | +8/-0 | — | money | `describe "total"` +8 |
| `src/basics.rb` | A | 12 | +12 | +19/-0 | — | — | `nested` +6<br>`linear` +4<br>`logical` +2 |
| `src/declarative.rb` | A | 8 | 0 | +11/-0 | — | — | — |
| `src/noise.rb` | A | 4 | +4 | +21/-0 | — | — | `load` +2<br>`Service#run` +2 |
| `src/broken.rb` | A | 0 | 0 | +4/-0 | — | — | — |

### Not fully parsed (1)

Broken code, or syntax newer than the parser. Scored on what parsed; the numbers may be off.

- `src/broken.rb`

Thresholds: S < 100 · M < 300 · L < 450 · XL ≥ 450 (nested_ops, summed across files). `peak` = heaviest single function; shown only when it grew sharply (⚠️ old→new) or a new file starts heavy.

<!--SIGNALS {"pr":null,"repo":null,"headSha":null,"base":"base","head":"main","totals":{"diffNested":249,"impact":234,"diffVerdict":"M","impactVerdict":"M","filesScored":11,"filesSkipped":0},"files":[{"path":"src/grown.rb","link":null,"status":"M","diffNested":79,"impactDelta":78,"added":29,"deleted":2,"riskTags":["money"],"priority":119,"readability":{"old":{"peak":1},"new":{"peak":79}},"topFns":[{"name":"total","delta":78,"headNested":79,"link":null}]},{"path":"src/control_flow.rb","link":null,"status":"A","diffNested":61,"impactDelta":61,"added":79,"deleted":0,"riskTags":[],"priority":61,"readability":{"old":null,"new":{"peak":14}},"topFns":[{"name":"loops","delta":14,"headNested":14,"link":null},{"name":"cases","delta":10,"headNested":10,"link":null},{"name":"guarded","delta":10,"headNested":10,"link":null}]},{"path":"src/chains.rb","link":null,"status":"A","diffNested":25,"impactDelta":25,"added":27,"deleted":0,"riskTags":[],"priority":25,"readability":{"old":null,"new":{"peak":7}},"topFns":[{"name":"split","delta":7,"headNested":7,"link":null},{"name":"chained","delta":6,"headNested":6,"link":null},{"name":"nested","delta":6,"headNested":6,"link":null}]},{"path":"src/quirks.rb","link":null,"status":"A","diffNested":21,"impactDelta":21,"added":35,"deleted":0,"riskTags":[],"priority":21,"readability":{"old":null,"new":{"peak":9}},"topFns":[{"name":"each_paid","delta":9,"headNested":9,"link":null},{"name":"suffixes","delta":6,"headNested":6,"link":null},{"name":"accessors","delta":5,"headNested":5,"link":null}]},{"path":"src/callbacks.rb","link":null,"status":"A","diffNested":15,"impactDelta":10,"added":26,"deleted":0,"riskTags":[],"priority":15,"readability":{"old":null,"new":{"peak":5}},"topFns":[{"name":"describe \"total\"","delta":5,"headNested":5,"link":null},{"name":"get \"/users\"","delta":1,"headNested":1,"link":null},{"name":"task :cleanup","delta":1,"headNested":1,"link":null}]},{"path":"src/names.rb","link":null,"status":"A","diffNested":15,"impactDelta":15,"added":42,"deleted":0,"riskTags":[],"priority":15,"readability":{"old":null,"new":{"peak":4}},"topFns":[{"name":"Order#total","delta":4,"headNested":4,"link":null},{"name":"outer","delta":4,"headNested":4,"link":null},{"name":"free","delta":1,"headNested":1,"link":null}]},{"path":"spec/grown_spec.rb","link":null,"status":"A","diffNested":9,"impactDelta":8,"added":8,"deleted":0,"riskTags":["money"],"priority":14,"readability":{"old":null,"new":{"peak":8}},"topFns":[{"name":"describe \"total\"","delta":8,"headNested":8,"link":null}]},{"path":"src/basics.rb","link":null,"status":"A","diffNested":12,"impactDelta":12,"added":19,"deleted":0,"riskTags":[],"priority":12,"readability":{"old":null,"new":{"peak":6}},"topFns":[{"name":"nested","delta":6,"headNested":6,"link":null},{"name":"linear","delta":4,"headNested":4,"link":null},{"name":"logical","delta":2,"headNested":2,"link":null}]},{"path":"src/declarative.rb","link":null,"status":"A","diffNested":8,"impactDelta":0,"added":11,"deleted":0,"riskTags":[],"priority":8,"readability":{"old":null,"new":null},"topFns":[]},{"path":"src/noise.rb","link":null,"status":"A","diffNested":4,"impactDelta":4,"added":21,"deleted":0,"riskTags":[],"priority":4,"readability":{"old":null,"new":{"peak":2}},"topFns":[{"name":"load","delta":2,"headNested":2,"link":null},{"name":"Service#run","delta":2,"headNested":2,"link":null}]},{"path":"src/broken.rb","link":null,"status":"A","diffNested":0,"impactDelta":0,"added":4,"deleted":0,"riskTags":[],"priority":0,"readability":{"old":null,"new":null},"topFns":[],"parseErrors":true}],"reviewFirst":[{"path":"src/grown.rb","link":null,"priority":119,"why":["money path"],"fns":[{"name":"total","delta":78,"headNested":79,"link":null}]},{"path":"src/control_flow.rb","link":null,"priority":61,"why":["new file"],"fns":[{"name":"loops","delta":14,"headNested":14,"link":null},{"name":"cases","delta":10,"headNested":10,"link":null},{"name":"guarded","delta":10,"headNested":10,"link":null}]},{"path":"src/chains.rb","link":null,"priority":25,"why":["new file"],"fns":[{"name":"split","delta":7,"headNested":7,"link":null},{"name":"chained","delta":6,"headNested":6,"link":null},{"name":"nested","delta":6,"headNested":6,"link":null}]},{"path":"src/quirks.rb","link":null,"priority":21,"why":["new file"],"fns":[{"name":"each_paid","delta":9,"headNested":9,"link":null},{"name":"suffixes","delta":6,"headNested":6,"link":null},{"name":"accessors","delta":5,"headNested":5,"link":null}]},{"path":"src/callbacks.rb","link":null,"priority":15,"why":["new file"],"fns":[{"name":"describe \"total\"","delta":5,"headNested":5,"link":null},{"name":"get \"/users\"","delta":1,"headNested":1,"link":null},{"name":"task :cleanup","delta":1,"headNested":1,"link":null}]}],"riskFlags":{"pathRisk":[{"path":"src/grown.rb","tags":["money"]},{"path":"spec/grown_spec.rb","tags":["money"]}],"bigRefactor":[],"hotspots":[{"path":"src/grown.rb","fn":"total","delta":78,"headNested":79,"link":null}]}} -->
