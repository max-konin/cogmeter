# One of each category on its own line, then the same under nesting.

def linear(order)
  order.total = price(order)
  order.count += 1
  return order.total
end

def logical(reply)
  reply.ok && reply.fresh || reply.cached
end

def nested(orders)
  for order in orders
    if order.paid
      ship(order)
    end
  end
end
