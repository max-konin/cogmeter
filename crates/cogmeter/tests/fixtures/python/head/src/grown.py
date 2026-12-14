# The head version: the function grew past the hotspot threshold.
def total(order):
    total = zero()

    for line in order.lines:
        if line.active:
            match line.kind:
                case Kind.ITEM:
                    if line.discounted:
                        total += discount(line)
                    else:
                        total += price(line)
                case Kind.FEE:
                    for part in line.parts:
                        if part.taxed:
                            total += tax(part)
                        else:
                            total += part.amount
                case _:
                    while pending(line):
                        total += settle(line)

    return total
