// @ts-nocheck: fixtures call names that are never declared.
export function trimmed(x) {
  if (x) {
    g();
  }
  return h();
}

const table = {
  "a | b": () => {
    if (p) q();
  },
  "x --> y": () => {
    if (p) q();
  },
};
