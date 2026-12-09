// The policy of these fixtures lists `log` and `println` as side effects, so
// calls on them are free. The unit tests score this file under the defaults too.

fn load(store: &Store) {
    log::info!("start");
    println!("loading");
    store.read(1);
    eprintln!("not listed");
}

// An injected logger is the same noise as a global one.
impl Service {
    fn run(&self) {
        self.log.info("start");
        log.info("again");
        self.store.save(1);
        other.log.info("not a listed receiver");
    }
}
