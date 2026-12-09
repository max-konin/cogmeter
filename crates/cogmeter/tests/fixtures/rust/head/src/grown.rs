// The head version: the function grew past the hotspot threshold.
fn total(order: &Order) -> Money {
    let mut total = zero();

    for line in &order.lines {
        if line.active {
            match line.kind {
                Kind::Item => {
                    if line.discounted {
                        total += discount(line);
                    } else {
                        total += price(line);
                    }
                }
                Kind::Fee => {
                    for part in &line.parts {
                        if part.taxed {
                            total += tax(part);
                        } else {
                            total += part.amount;
                        }
                    }
                }
                _ => {
                    while pending(line) {
                        total += settle(line);
                    }
                }
            }
        }
    }

    return total;
}
