# The policy of these fixtures lists `logger`, `Rails.logger` and `puts` as side
# effects, so calls on them are free. The unit tests score this file under the
# defaults too.

def load(store)
  logger.info("start")
  puts "loading"
  store.read(1)
  warn "not listed"
end

# An injected logger is the same noise as a global one.
class Service
  def run
    @logger.info("start")
    self.logger.info("again")
    Rails.logger.info("and again")
    @store.save(1)
    other.logger.info("not a listed receiver")
  end
end
