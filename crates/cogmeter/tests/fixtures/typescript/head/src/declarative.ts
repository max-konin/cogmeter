// @ts-nocheck: fixtures call names that are never declared.
// A top-level initializer with no imperative code counts once as `declarative`;
// one with an assignment inside is scored node by node.

export const schema = z.object({ a: z.string(), b: z.array(z.number()) });

const counter = run(() => {
  total = 1;
});

// An export with no declaration has no initializer to look at.
export { counter };
