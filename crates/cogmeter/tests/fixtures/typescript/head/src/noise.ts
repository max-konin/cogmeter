// @ts-nocheck: fixtures call names that are never declared.
// Under the default policy no receiver is a side effect, so logger.info counts.
// The tests run this file again with side_effect_receivers = ["logger"].

async function load() {
  logger.info("start");
  await fetchAll();
  await fetchOne<User>(1);
  sql`select 1`;
  save();
}

// An injected logger is the same noise as a global one.
class Service {
  run() {
    this.logger.info("start");
    this.repository.save();
    other.logger.info("not a listed receiver");
  }
}
