// @ts-nocheck: fixtures call names that are never declared.
// An ES module: `.mts` is TypeScript too.
export function fromModule(x: Input) {
  if (x.ok) {
    return use(x);
  }
  return null;
}
