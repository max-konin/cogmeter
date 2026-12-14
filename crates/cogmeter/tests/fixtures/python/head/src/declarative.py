# A value built with calls counts once, however long it is: at the top of a
# module or in the body of a class.

LIMITS = Limits().per_minute(60).per_hour(1000).burst(10)

router = Router(prefix="/orders")


class Order(Model):
    name = CharField(max_length=40)
    total = DecimalField(digits=10, places=2)


# One with a branch in it is code, and is counted as code.
MODE = slow() if DEBUG else fast()
