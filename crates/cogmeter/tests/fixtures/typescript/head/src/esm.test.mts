// @ts-nocheck: fixtures call names that are never declared.
// A test of a `.mts` file: skipped, and it is the spec of `esm.mts`.
export function checks(x: Input) {
  if (x.ok) {
    return use(x);
  }
  return null;
}
