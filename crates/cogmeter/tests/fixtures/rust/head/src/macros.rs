// A macro is one call. What it holds is tokens, not a tree, and is read as
// tokens: a call, `&&` and a branch inside it count as they do outside.
fn plain(order: &Order) {
    println!("{}", order.id);
}

// `price(order)` is a call; a method with no arguments and a variant are not.
fn with_calls(order: &Order) -> Vec<u64> {
    vec![price(order), order.total(), Money::Cents(5).value()]
}

// `&&` and `||` between values count; the `||` of a closure does not.
fn with_logic(order: &Order) {
    assert!(order.paid && check(order) || order.free);
    spawn!(|| order.id);
}

// The block of an arm and the block of an `if` sit one level deeper each.
async fn with_blocks(rx: &mut Receiver) {
    tokio::select! {
        message = rx.recv() => {
            if message.is_empty() {
                skip(message);
            }
        }
        _ = sleep(TIMEOUT) => {}
    }
}

// The body of `macro_rules!` is a template, not code that runs here.
macro_rules! twice {
    ($value:expr) => {
        if $value {
            run($value)
        }
    };
}
