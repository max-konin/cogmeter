# A constant built with calls counts once, however long it is: at the top of a
# file or in a class, where Ruby keeps most of them.

LIMITS = Limits.new.per_minute(60).per_hour(1000).burst(10)

class Router
  ROUTES = [route("/a", list(1)), route("/b", show(1))].freeze

  # One with a branch in it is code, and is counted as code.
  MODE = ENV["DEBUG"] ? Mode.slow(1) : Mode.fast(1)
end
