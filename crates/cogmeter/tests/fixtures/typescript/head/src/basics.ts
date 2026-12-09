// @ts-nocheck: fixtures call names that are never declared.
// Every category costs 1 and depth multiplies it: weight × (1 + depth).

function linear() {
  a();
  b();
  c();
  d();
}

// if 1 + for 2 + if 3 + run() at depth 3 = 4
function nested(x: number) {
  if (x > 0) {
    for (const i of items) {
      if (i) run(i);
    }
  }
}
