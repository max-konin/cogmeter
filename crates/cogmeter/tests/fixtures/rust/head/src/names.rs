// How functions are named: methods take the name of their type, closures the
// name they are bound to, nested functions the name of the function around them.

fn free() {
    run();
}

struct Order;

impl Order {
    #[inline]
    #[must_use]
    fn total(&self) -> Money {
        let add = |a, b| plus(a, b);

        self.lines.iter().fold(zero(), add)
    }
}

struct Cart<T>(T);

impl<T> Cart<T> {
    fn total(&self) -> Money {
        sum(&self.0)
    }
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "order")
    }
}

trait Shape {
    fn area(&self) -> f64;

    fn double(&self) -> f64 {
        twice(self.area())
    }
}

fn outer() {
    fn inner() {
        run();
    }

    spawn(move || inner());
    spawn(move || run());
}

mod billing {
    pub fn charge() {
        run();
    }
}
