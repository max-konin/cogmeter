# A chain of iterator methods is a sequence, not nesting: it costs the same as
# the same calls on separate lines. Only the blocks sit one level deeper.

def chained(xs)
  xs.select { |x| keep(x) }.map { |x| convert(x) }
end

def split(xs)
  kept = xs.select { |x| keep(x) }

  kept.map { |x| convert(x) }
end

# The inner select is inside the block of map: this is nesting.
def nested(xs, ys)
  xs.map { |x| ys.select { |y| same(x, y) } }
end

# An argument that is not a block is still one level deeper.
def argument(xs)
  return xs.reduce(start(xs), :+)
end

# The block of a method that is not an iterator is not nesting.
def plain(path)
  File.open(path) { |file| parse(file) }
end
