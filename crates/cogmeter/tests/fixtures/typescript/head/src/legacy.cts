// @ts-nocheck: fixtures call names that are never declared.
// A CommonJS module: `.cts` is TypeScript too.
export function fromCommon(x: Input) {
  if (x.ok) {
    return use(x);
  }
  return null;
}
