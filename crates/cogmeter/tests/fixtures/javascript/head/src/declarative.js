// A table of constants is read once, as a builder chain, not line by line.
export const routes = {
  home: route("/"),
  user: route("/users/:id"),
  order: route("/orders/:id"),
};

// An assignment to `module.exports` is not a declaration: it is read line by line.
module.exports = {
  retries: 3,
  backoff: seconds(2),
};
