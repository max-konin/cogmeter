// @ts-nocheck: fixtures call names that are never declared.
// Skipped: a migration.
export function up(x: Input) {
  if (x.ok) {
    return use(x);
  }
  return null;
}
