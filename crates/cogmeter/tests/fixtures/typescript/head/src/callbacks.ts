// @ts-nocheck: fixtures call names that are never declared.
// A function with no name at the top of a file is named by the code it is
// written in, so adding one does not rename the rest.

app.get("/users", (request) => {
  if (request.query) list(request);
});

app.get("/orders", (request) => {
  find(request);
});

export default async () => {
  await start();
};

setTimeout(() => tick());
setTimeout(() => tock());

// One that starts a line is named by the first line of its statement.
export const removeHook = makeRoute(
  { method: "delete" },
  async (request) => {
    await remove(request);
  },
);
