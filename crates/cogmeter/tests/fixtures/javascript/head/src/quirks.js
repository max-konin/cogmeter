// What JavaScript has and TypeScript files rarely show.

// A side-effect receiver of the policy is free.
function noisy(x) {
  console.log(x);
  logger.info(x);
  return save(x);
}

// A tagged template is not a call; `??=` is not a counted assignment.
function tagged(db, id) {
  db.cache ??= {};
  return sql`select * from users where id = ${id}`;
}

// A label, `with`-free old style: `var`, `arguments`, a comma, `==`.
function old() {
  var total = 0;

  outer: for (var i = 0; i < arguments.length; i++) {
    for (var j = 0; j < i; j++) {
      if (arguments[j] == null) {
        continue outer;
      }

      total += arguments[j];
    }
  }

  return total;
}

// A promise chain: the callbacks are part of the function.
function chained(url) {
  return fetch(url)
    .then((response) => response.json())
    .catch((error) => {
      report(error);
      return null;
    });
}

// A comparison that looks like a generic call is still plain JavaScript.
function compare(a, b, c) {
  return a < b || b > c;
}
