# `require` is an import, not a call.
require "json"

# A method called with no arguments reads a value: Ruby writes an attribute
# and such a call the same way. With an argument or a block it is a call.
def accessors(names)
  count = names.size
  copy = names.compact.uniq

  names.first&.strip || fallback(names)
  reserve(count)

  copy
end

# `yield` calls the block of the caller; `raise` is an exception, not a call.
def each_paid(orders)
  raise ArgumentError, "no orders" if orders.empty?

  orders.each { |order| yield order if order.paid }
end

# An endless method. `||=` is not counted, as `??=` is not.
def cached(key) = @cache[key] ||= compute(key)

# With no arguments the name decides: `?` asks and is free, `!` acts and is a
# call. A bare word with neither is not told from a variable and is free.
def suffixes(order)
  return unless ready? && order.paid?

  save!
  order.ship!
  flush
  notify()
end
