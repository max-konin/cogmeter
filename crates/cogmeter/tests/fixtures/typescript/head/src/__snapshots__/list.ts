// @ts-nocheck: fixtures call names that are never declared.
// Skipped: a snapshot.
export function snapshot(x: Input) {
  if (x.ok) {
    return use(x);
  }
  return null;
}
