# An awaited call is only the await; a raised exception is only the raise.
async def typed(client):
    parsed = parse("1")

    if parsed is None:
        raise ValueError("empty")

    return await client.get(parsed)


# `:=` is an assignment; an annotation with no value is not.
def walrus(lines):
    count: int

    while (line := next_line(lines)) is not None:
        count = size(line)

    return count


# A generator function: `yield` suspends it.
def paid(orders):
    for order in orders:
        if order.paid:
            yield order
