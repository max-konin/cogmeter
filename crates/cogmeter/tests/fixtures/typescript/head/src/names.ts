// @ts-nocheck: fixtures call names that are never declared.
// Functions are matched between base and head by these qualified names.

export const handler = async (x: Job) => {
  await x.run();
};

class Store {
  @Cached()
  method() {
    return items.map((i) => i + 1);
  }

  field = () => 1;

  constructor() {}

  get size() {
    return this.n;
  }

  // Overloads are functions too, so the implementation is `overloaded#2`.
  overloaded(a: string): void;
  overloaded(a: number): void;
  overloaded(a: unknown) {
    log(a);
  }
}

const obj = {
  key: function () {},
  other() {},
  "quoted-key": () => go(),
};

function* gen() {
  yield* inner();
}

setTimeout(() => tick());
