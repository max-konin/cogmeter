# How functions are named: a method takes the name of its class, a lambda the
# name it is bound to, a nested function the name of the function around it.


def free():
    run()


class Order:
    @property
    @cached
    def total(self):
        add = lambda a, b: plus(a, b)

        return reduce(add, self.lines, zero())

    @classmethod
    def find(cls, key):
        return load(key)

    class Meta:
        def label(self):
            return name(self)


class Cart:
    def total(self):
        return sum(self.items)


def outer():
    def inner():
        run()

    spawn(lambda: inner())
    spawn(lambda: run())
