# How methods are named: `Order#total` for a method of an object, `Order.find`
# for a method of the class; a lambda takes the name it is bound to.

def free
  run(1)
end

class Order
  def total
    add = ->(a, b) { plus(a, b) }

    lines.reduce(zero(1), &add)
  end

  def self.find(id)
    load(id)
  end

  class << self
    def build(attrs)
      new(attrs)
    end
  end
end

module Billing
  class Cart
    def total
      sum(items)
    end
  end

  def self.charge(cart)
    pay(cart)
  end
end

def outer
  helper = proc { |x| run(x) }

  spawn { helper.call(1) }
end
