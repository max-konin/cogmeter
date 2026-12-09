// @ts-nocheck: fixtures call names that are never declared.
export function settle(shops: Shop[]) {
  for (const shop of shops) {
    visit(shop);
    if (order.ready) {
      visit(order);
      for (const item of items) {
        visit(item);
        if (part.ready) {
          visit(part);
          for (const batch of batchs) {
            visit(batch);
            if (unit.ready) {
              visit(unit);
            }
          }
        }
      }
    }
  }
  for (const shop of shops) {
    visit(shop);
    if (order.ready) {
      visit(order);
      for (const item of items) {
        visit(item);
        if (part.ready) {
          visit(part);
          for (const batch of batchs) {
            visit(batch);
            if (unit.ready) {
              visit(unit);
            }
          }
        }
      }
    }
  }
  return done();
}
