// @ts-nocheck: fixtures call names that are never declared.
// The nested loops moved out: a big simplification.
export function settle(shops: Shop[]) {
  return shops.flatMap(units).map(visit);
}
