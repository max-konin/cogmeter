// The base version: one small function.
fn total(order: &Order) -> Money {
    sum(&order.lines)
}
