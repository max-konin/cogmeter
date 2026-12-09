// Every construct that branches, loops or nests.

fn branches(order: &Order) -> u32 {
    if order.paid {
        one()
    } else if order.held {
        two()
    } else {
        three()
    }
}

fn matches(state: State) -> u32 {
    match state {
        State::New => start(),
        State::Done | State::Failed => {
            if retry() {
                again()
            } else {
                0
            }
        }
        _ => 0,
    }
}

fn loops(queue: &mut Queue) {
    while queue.busy() {
        wait();
    }

    loop {
        if queue.empty() {
            break;
        }

        queue.pop();
    }

    while let Some(job) = queue.next() {
        run(job);
    }
}

// `if let` is an `if`; `let ... else` is a branch too.
fn patterns(input: Option<Order>) -> u32 {
    let Some(order) = input else {
        return 0;
    };

    if let Some(coupon) = order.coupon {
        apply(coupon);
    }

    order.total
}

// `?` is free.
fn fallible(path: &Path) -> Result<Config, Error> {
    let text = read(path)?;
    let config = parse(&text)?;

    Ok(config)
}
