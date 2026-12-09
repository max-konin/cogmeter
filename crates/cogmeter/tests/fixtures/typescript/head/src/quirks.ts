// @ts-nocheck: fixtures call names that are never declared.
// Rules that look odd: they decide what counts as the body of an arrow.

// A concise arrow body does not count its top node: f(f(x)) scores only the inner call.
const twice = (x: number) => f(f(x));

// In parentheses the ternary is a child of the body, so it counts: 1 + a() 2 + b() 2.
const pick = (x: boolean) => (x ? a() : b());

// The inner arrow is the outer one's body, so its content counts in both.
const curry = (a: number) => (b: number) => a + g(b);
