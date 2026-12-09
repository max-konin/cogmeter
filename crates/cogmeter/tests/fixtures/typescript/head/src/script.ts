// @ts-nocheck: fixtures call names that are never declared.
// Heavy changed lines that belong to no function.
const shops = load();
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
