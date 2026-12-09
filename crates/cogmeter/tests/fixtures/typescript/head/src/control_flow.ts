// @ts-nocheck: fixtures call names that are never declared.
function branches(x: number) {
  if (x) {
    a();
  } else if (y) {
    b();
  } else {
    c();
  }
  switch (x) {
    case 1:
      return one();
    default:
      return 0;
  }
}

function errors() {
  try {
    risky();
  } catch (e) {
    throw wrap(e);
  } finally {
    done();
  }
}

function expressions(a: boolean, b: boolean) {
  const v = (a && b) || (c ?? d);
  let n = 0;
  n += 1;
  n++;
  n %= 2;
  return a ? b : v;
}

function loops(list: number[]) {
  for (let i = 0; i < list.length; i++) {}
  for (const k in obj) {}
  while (cond()) {}
  do {
    step();
  } while (more());
  list.forEach((x) => {
    if (x) use(x);
  });
}
