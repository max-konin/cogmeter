// @ts-nocheck: fixtures call names that are never declared.
export function fresh(xs) {
  return xs.filter((x) => keep(x)).map((x) => convert(x));
}
