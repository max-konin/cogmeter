// @ts-nocheck: fixtures call names that are never declared.
export function stays(xs) {
  for (const x of xs) {
    if (x.ready) {
      send(x);
    }
  }
}

export function extra(a) {
  if (a) b();
}
