// @ts-nocheck: fixtures call names that are never declared.
export function trimmed(x) {
  return h();
}

const table = {
  "a | b": () => {
    if (p) q();
    else r();
  },
  "x --> y": () => {
    if (p) q();
    else r();
  },
};
