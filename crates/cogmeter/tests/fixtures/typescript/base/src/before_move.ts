// @ts-nocheck: fixtures call names that are never declared.
// Moved with no change: skipped.
export function steady(x: Input) {
  if (x.ok) {
    return use(x);
  }
  return keep(x);
}
