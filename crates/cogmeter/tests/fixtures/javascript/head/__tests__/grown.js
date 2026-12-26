// A Jest test with no `.test.` in its name: the folder makes it a test.
it("sums paid items", () => {
  expect(total(order)).toBe(3);
});
