// A tuple struct or an enum variant is written as a call but runs no code.
fn wrap(amount: u64) -> Result<Option<Money>, Error> {
    let money = Money::Cents(amount);

    Ok(Some(money))
}

// A call with a turbofish is a call; an awaited call is only the await.
async fn typed(client: &Client) -> Vec<u8> {
    let parsed = parse::<u32>("1");

    client.get::<Vec<u8>>(parsed).await
}

// A method called with no arguments reads or converts a value: it is free.
// The same method with an argument, and a free function, are calls.
fn accessors(names: &[String]) -> Vec<String> {
    let count = names.len();
    let copy = names.iter().cloned().collect::<Vec<_>>();

    names.first().cloned().unwrap_or(fallback());
    reserve(count);

    copy
}

// The tests of a file live in the file and are not scored.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps() {
        if let Ok(Some(money)) = wrap(5) {
            assert_eq!(money, Money::Cents(5));
        }
    }
}
