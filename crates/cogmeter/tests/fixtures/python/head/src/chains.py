# A comprehension is the `map` and `filter` of Python: it is one loop, and what
# it holds sits one level deeper.


def mapped(xs):
    return [convert(x) for x in xs]


def filtered(xs):
    return [convert(x) for x in xs if keep(x)]


# The inner comprehension is inside the outer one: this is nesting.
def nested(xs, ys):
    return [[y for y in ys if same(x, y)] for x in xs]


# A generator as the only argument of a call.
def total(orders):
    return sum(order.price for order in orders)


# The arguments of `map` and `filter` sit one level deeper too.
def argument(xs):
    return list(map(convert, filter(keep, xs)))
