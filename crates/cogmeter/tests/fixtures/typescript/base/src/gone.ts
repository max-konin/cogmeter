// @ts-nocheck: fixtures call names that are never declared.
// Deleted in head: a deleted file is skipped, not scored.
export function gone(order) {
  while (order.pending) {
    try {
      ship(order);
    } catch (error) {
      report(error);
    }
  }
  return order.total > 0 ? order.total : 0;
}
