# One of each category on its own line, then the same under nesting.


def linear(order):
    order.total = price(order)
    order.count += 1
    return order.total


async def suspended(client):
    reply = await client.fetch()
    return reply.ok and reply.fresh or reply.cached


def nested(orders):
    for order in orders:
        if order.paid:
            ship(order)
