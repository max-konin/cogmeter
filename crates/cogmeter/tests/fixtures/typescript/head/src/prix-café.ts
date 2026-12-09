// @ts-nocheck: fixtures call names that are never declared.
export function price(item) {
  if (item.discount) {
    return item.cost - item.discount;
  }
  return item.cost;
}
