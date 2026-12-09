// @ts-nocheck: fixtures call names that are never declared.
// A chain of array methods is a sequence, not nesting: it costs the same as
// the same calls on separate lines. Only the arguments sit one level deeper.

function chained(xs) {
  return xs.filter((x) => keep(x)).map((x) => convert(x));
}

function split(xs) {
  const kept = xs.filter((x) => keep(x));
  return kept.map((x) => convert(x));
}

// The inner filter is inside the callback of map: this is nesting.
function nested(xs, ys) {
  return xs.map((x) => {
    return ys.filter((y) => {
      return match(x, y);
    });
  });
}

// An argument that is not a callback is still one level deeper.
function argument(xs) {
  return xs.reduce(add, start());
}
