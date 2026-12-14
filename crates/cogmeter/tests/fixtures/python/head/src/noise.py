# The policy of these fixtures lists `logger` and `print` as side effects, so
# calls on them are free. The unit tests score this file under the defaults too.


def load(store):
    logger.info("start")
    print("loading")
    store.read(1)
    warn("not listed")


# An injected logger is the same noise as a global one.
class Service:
    def run(self):
        self.logger.info("start")
        logger.info("again")
        self.store.save(1)
        other.logger.info("not a listed receiver")
