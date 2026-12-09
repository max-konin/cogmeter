## Cognitive complexity

| metric | total | verdict |
|---|---:|:---:|
| Diff complexity (literal changed lines) | 492 | 🔴 XL |
| Function-impact Δ (touched functions, NEW − OLD) | +223 | 🟡 M |

Compared `base...main` — 22 files scored, 9 skipped.

<!--NARRATIVE-->

### 📊 Files by impact

| file | status | diff nested | impact Δ | churn | peak | risk | top functions |
|---|:---:|---:|---:|---:|:---:|---|---|
| `src/heavy.ts` | A | 98 | +98 | +41/-0 | 98 | core | `reconcile` +98 |
| `src/script.ts` | M | 144 | 0 | +55/-0 | — | — | — |
| `src/grown.ts` | M | 72 | +72 | +31/-0 | ⚠️ 1→73 | — | `total` +72 |
| `src/untangled.ts` | M | 3 | -95 | +2/-37 | — | — | `settle` -95 |
| `src/control_flow.ts` | A | 56 | +54 | +47/-0 | 18 | — | `branches` +18<br>`errors` +13<br>`loops` +13 |
| `src/chains.ts` | A | 30 | +16 | +26/-0 | — | — | `argument` +4<br>`chained` +3<br>`split` +3 |
| `src/basics.ts` | A | 14 | +14 | +18/-0 | — | — | `nested` +10<br>`linear` +4 |
| `src/names.ts` | A | 10 | +6 | +40/-0 | — | — | `method` +2<br>`handler` +1<br>`size` +1 |
| `src/quirks.ts` | A | 3 | +8 | +11/-0 | — | — | `pick` +5<br>`twice` +1<br>`curry` +1 |
| `src/component.tsx` | A | 7 | +5 | +8/-0 | — | — | `List.<anon>` +3<br>`List` +2 |
| `src/new.ts` | A | 7 | +3 | +4/-0 | — | — | `fresh` +3 |
| `src/noise.ts` | A | 7 | +7 | +20/-0 | — | — | `load` +4<br>`run` +3 |
| `src/esm.mts` | A | 6 | +6 | +8/-0 | — | — | `fromModule` +6 |
| `src/esm.test.mts` | A | 6 | +6 | +8/-0 | — | — | `checks` +6 |
| `src/legacy.cts` | A | 6 | +6 | +8/-0 | — | — | `fromCommon` +6 |

<details><summary>7 lower-impact files</summary>

| file | status | diff nested | impact Δ | churn | peak | risk | top functions |
|---|:---:|---:|---:|---:|:---:|---|---|
| `src/say "hi"	now.ts` | A | 6 | +6 | +5/-0 | — | — | `greet` +6 |
| `src/prix-café.ts` | M | 3 | +3 | +3/-0 | — | money | `price` +3 |
| `src/a.ts` | M | 4 | +1 | +2/-3 | — | — | `trimmed` -3<br>`"a \| b"` +2<br>`"x --> y"` +2 |
| `src/new.spec.ts` | A | 4 | +3 | +4/-0 | — | — | `<anon>` +3 |
| `src/declarative.ts` | A | 3 | +1 | +12/-0 | — | — | `<anon>` +1 |
| `src/renamed.ts` | R | 3 | +3 | +4/-0 | — | — | `extra` +3 |
| `src/broken.ts` | A | 0 | 0 | +4/-0 | — | — | — |

</details>

<details><summary>Skipped (9)</summary>

- `README.md` — unsupported language
- `src/__snapshots__/list.ts` — excluded by the policy
- `src/after_move.ts` — rename (unchanged)
- `src/generated/client.ts` — excluded by the policy
- `src/gone.ts` — deleted
- `src/link.ts` — symbolic link
- `src/migrations/001_init.ts` — excluded by the policy
- `src/types/api.d.ts` — unsupported language
- `src/types/esm.d.mts` — unsupported language

</details>

### Not fully parsed (1)

Broken code, or syntax newer than the parser. Scored on what parsed; the numbers may be off.

- `src/broken.ts`

Thresholds: S < 100 · M < 300 · L < 450 · XL ≥ 450 (nested_ops, summed across files). `peak` = heaviest single function; shown only when it grew sharply (⚠️ old→new) or a new file starts heavy.

<!--SIGNALS {"pr":null,"repo":null,"headSha":null,"base":"base","head":"main","totals":{"diffNested":492,"impact":223,"diffVerdict":"XL","impactVerdict":"M","filesScored":22,"filesSkipped":9},"files":[{"path":"src/heavy.ts","link":null,"status":"A","diffNested":98,"impactDelta":98,"added":41,"deleted":0,"riskTags":["core"],"noDirectSpec":true,"priority":168,"readability":{"old":null,"new":{"peak":98,"anonShare":0}},"topFns":[{"name":"reconcile","delta":98,"headNested":98,"link":null}]},{"path":"src/script.ts","link":null,"status":"M","diffNested":144,"impactDelta":0,"added":55,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":144,"readability":{"old":null,"new":null},"topFns":[]},{"path":"src/grown.ts","link":null,"status":"M","diffNested":72,"impactDelta":72,"added":31,"deleted":0,"riskTags":[],"noDirectSpec":true,"priority":97,"readability":{"old":{"peak":1,"anonShare":0},"new":{"peak":73,"anonShare":0}},"topFns":[{"name":"total","delta":72,"headNested":73,"link":null}]},{"path":"src/untangled.ts","link":null,"status":"M","diffNested":3,"impactDelta":-95,"added":2,"deleted":37,"riskTags":[],"noDirectSpec":false,"priority":95,"readability":{"old":{"peak":98,"anonShare":0},"new":{"peak":3,"anonShare":0}},"topFns":[{"name":"settle","delta":-95,"headNested":3,"link":null}]},{"path":"src/control_flow.ts","link":null,"status":"A","diffNested":56,"impactDelta":54,"added":47,"deleted":0,"riskTags":[],"noDirectSpec":true,"priority":81,"readability":{"old":null,"new":{"peak":18,"anonShare":0.05555555555555555}},"topFns":[{"name":"branches","delta":18,"headNested":18,"link":null},{"name":"errors","delta":13,"headNested":13,"link":null},{"name":"loops","delta":13,"headNested":13,"link":null}]},{"path":"src/chains.ts","link":null,"status":"A","diffNested":30,"impactDelta":16,"added":26,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":30,"readability":{"old":null,"new":{"peak":4,"anonShare":0.25}},"topFns":[{"name":"argument","delta":4,"headNested":4,"link":null},{"name":"chained","delta":3,"headNested":3,"link":null},{"name":"split","delta":3,"headNested":3,"link":null}]},{"path":"src/basics.ts","link":null,"status":"A","diffNested":14,"impactDelta":14,"added":18,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":14,"readability":{"old":null,"new":{"peak":10,"anonShare":0}},"topFns":[{"name":"nested","delta":10,"headNested":10,"link":null},{"name":"linear","delta":4,"headNested":4,"link":null}]},{"path":"src/names.ts","link":null,"status":"A","diffNested":10,"impactDelta":6,"added":40,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":10,"readability":{"old":null,"new":{"peak":2,"anonShare":0}},"topFns":[{"name":"method","delta":2,"headNested":2,"link":null},{"name":"handler","delta":1,"headNested":1,"link":null},{"name":"size","delta":1,"headNested":1,"link":null}]},{"path":"src/quirks.ts","link":null,"status":"A","diffNested":3,"impactDelta":8,"added":11,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":8,"readability":{"old":null,"new":{"peak":5,"anonShare":0.125}},"topFns":[{"name":"pick","delta":5,"headNested":5,"link":null},{"name":"twice","delta":1,"headNested":1,"link":null},{"name":"curry","delta":1,"headNested":1,"link":null}]},{"path":"src/component.tsx","link":null,"status":"A","diffNested":7,"impactDelta":5,"added":8,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":7,"readability":{"old":null,"new":{"peak":3,"anonShare":0.6}},"topFns":[{"name":"List.<anon>","delta":3,"headNested":3,"link":null},{"name":"List","delta":2,"headNested":2,"link":null}]},{"path":"src/new.ts","link":null,"status":"A","diffNested":7,"impactDelta":3,"added":4,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":7,"readability":{"old":null,"new":{"peak":3,"anonShare":0}},"topFns":[{"name":"fresh","delta":3,"headNested":3,"link":null}]},{"path":"src/noise.ts","link":null,"status":"A","diffNested":7,"impactDelta":7,"added":20,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":7,"readability":{"old":null,"new":{"peak":4,"anonShare":0}},"topFns":[{"name":"load","delta":4,"headNested":4,"link":null},{"name":"run","delta":3,"headNested":3,"link":null}]},{"path":"src/esm.mts","link":null,"status":"A","diffNested":6,"impactDelta":6,"added":8,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":6,"readability":{"old":null,"new":{"peak":6,"anonShare":0}},"topFns":[{"name":"fromModule","delta":6,"headNested":6,"link":null}]},{"path":"src/esm.test.mts","link":null,"status":"A","diffNested":6,"impactDelta":6,"added":8,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":6,"readability":{"old":null,"new":{"peak":6,"anonShare":0}},"topFns":[{"name":"checks","delta":6,"headNested":6,"link":null}]},{"path":"src/legacy.cts","link":null,"status":"A","diffNested":6,"impactDelta":6,"added":8,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":6,"readability":{"old":null,"new":{"peak":6,"anonShare":0}},"topFns":[{"name":"fromCommon","delta":6,"headNested":6,"link":null}]},{"path":"src/say \"hi\"\tnow.ts","link":null,"status":"A","diffNested":6,"impactDelta":6,"added":5,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":6,"readability":{"old":null,"new":{"peak":6,"anonShare":0}},"topFns":[{"name":"greet","delta":6,"headNested":6,"link":null}]},{"path":"src/prix-café.ts","link":null,"status":"M","diffNested":3,"impactDelta":3,"added":3,"deleted":0,"riskTags":["money"],"noDirectSpec":false,"priority":5,"readability":{"old":{"peak":1,"anonShare":0},"new":{"peak":4,"anonShare":0}},"topFns":[{"name":"price","delta":3,"headNested":4,"link":null}]},{"path":"src/a.ts","link":null,"status":"M","diffNested":4,"impactDelta":1,"added":2,"deleted":3,"riskTags":[],"noDirectSpec":false,"priority":4,"readability":{"old":{"peak":5,"anonShare":0},"new":{"peak":5,"anonShare":0}},"topFns":[{"name":"trimmed","delta":-3,"headNested":2,"link":null},{"name":"\"a | b\"","delta":2,"headNested":5,"link":null},{"name":"\"x --\u003e y\"","delta":2,"headNested":5,"link":null}]},{"path":"src/new.spec.ts","link":null,"status":"A","diffNested":4,"impactDelta":3,"added":4,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":4,"readability":{"old":null,"new":{"peak":3,"anonShare":1}},"topFns":[{"name":"<anon>","delta":3,"headNested":3,"link":null}]},{"path":"src/declarative.ts","link":null,"status":"A","diffNested":3,"impactDelta":1,"added":12,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":3,"readability":{"old":null,"new":{"peak":1,"anonShare":1}},"topFns":[{"name":"<anon>","delta":1,"headNested":1,"link":null}]},{"path":"src/renamed.ts","link":null,"status":"R","diffNested":3,"impactDelta":3,"added":4,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":3,"readability":{"old":{"peak":6,"anonShare":0},"new":{"peak":6,"anonShare":0}},"topFns":[{"name":"extra","delta":3,"headNested":3,"link":null}]},{"path":"src/broken.ts","link":null,"status":"A","diffNested":0,"impactDelta":0,"added":4,"deleted":0,"riskTags":[],"noDirectSpec":false,"priority":0,"readability":{"old":null,"new":null},"topFns":[],"parseErrors":true}],"reviewFirst":[{"path":"src/heavy.ts","link":null,"priority":168,"why":["core path","no direct spec","impact +98","new file"],"fns":[{"name":"reconcile","delta":98,"headNested":98,"link":null}]},{"path":"src/script.ts","link":null,"priority":144,"why":["diff nested 144"],"fns":[]},{"path":"src/grown.ts","link":null,"priority":97,"why":["no direct spec"],"fns":[{"name":"total","delta":72,"headNested":73,"link":null}]},{"path":"src/untangled.ts","link":null,"priority":95,"why":["refactor -95"],"fns":[{"name":"settle","delta":-95,"headNested":3,"link":null}]},{"path":"src/control_flow.ts","link":null,"priority":81,"why":["no direct spec","new file"],"fns":[{"name":"branches","delta":18,"headNested":18,"link":null},{"name":"errors","delta":13,"headNested":13,"link":null},{"name":"loops","delta":13,"headNested":13,"link":null}]}],"riskFlags":{"noDirectSpec":["src/heavy.ts","src/grown.ts","src/control_flow.ts"],"pathRisk":[{"path":"src/heavy.ts","tags":["core"]},{"path":"src/prix-café.ts","tags":["money"]}],"bigRefactor":[{"path":"src/untangled.ts","delta":-95}],"hotspots":[{"path":"src/heavy.ts","fn":"reconcile","delta":98,"headNested":98,"link":null},{"path":"src/grown.ts","fn":"total","delta":72,"headNested":73,"link":null}]}} -->
