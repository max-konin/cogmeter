// The function grew: the diff report shows the change, not only the new score.
export function total(order) {
  let sum = 0;

  for (const item of order.items) {
    if (item.paid) {
      sum += price(item);
    } else if (item.gift) {
      note(item);
    }
  }

  return sum;
}
