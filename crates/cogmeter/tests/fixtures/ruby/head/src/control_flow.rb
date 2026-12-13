# Every construct that branches, loops or nests.

def branches(order)
  if order.paid
    one(order)
  elsif order.held
    two(order)
  else
    three(order)
  end
end

def cases(state)
  case state
  when :new
    start(state)
  when :done, :failed
    retry_later(state) unless state.final
  else
    skip(state)
  end
end

# `in` patterns are cases too.
def shapes(shape)
  case shape
  in { radius: }
    circle(radius)
  in [width, height] if width.positive?
    box(width, height)
  end
end

def loops(queue)
  while queue.busy
    wait(queue)
  end

  until queue.empty?
    queue.pop(1)
  end

  loop do
    break if queue.closed

    drain(queue)
  end

  run(queue.next) while queue.ready
end

# A ternary and a modifier are branches.
def short(order)
  return 0 if order.free

  order.paid ? full(order) : part(order)
end

# `begin` with a `rescue` is a try: what it holds sits one level deeper.
def guarded(path)
  begin
    read(path)
  rescue IOError => e
    report(e)
  ensure
    close(path)
  end
end

# The `rescue` of a method has no `begin` and nests nothing but its handler.
def fallible(path)
  parse(path)
rescue ParseError
  raise ConfigError, path
end

def quiet(path)
  parse(path) rescue nil
end
