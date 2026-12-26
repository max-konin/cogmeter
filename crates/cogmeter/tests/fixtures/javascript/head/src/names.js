// Functions are matched between base and head by these qualified names.

export const handler = async (job) => {
  await job.run();
};

class Store {
  #items = [];

  static create() {
    return new Store();
  }

  field = () => 1;

  get size() {
    return this.#items.length;
  }

  #check(item) {
    return valid(item);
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
