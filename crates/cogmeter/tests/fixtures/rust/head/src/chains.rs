// A chain of iterator methods is a sequence, not nesting: it costs the same as
// the same calls on separate lines. Only the arguments sit one level deeper.

fn chained(xs: &[Item]) -> Vec<Item> {
    xs.iter().filter(|x| keep(x)).map(|x| convert(x)).collect()
}

fn split(xs: &[Item]) -> Vec<Item> {
    let kept = xs.iter().filter(|x| keep(x));

    kept.map(|x| convert(x)).collect()
}

// The inner filter is inside the closure of map: this is nesting.
fn nested(xs: &[Item], ys: &[Item]) -> Vec<Vec<&Item>> {
    xs.iter()
        .map(|x| ys.iter().filter(|y| same(x, y)).collect())
        .collect()
}

// An argument that is not a closure is still one level deeper.
fn argument(xs: &[u32]) -> u32 {
    return xs.iter().fold(start(), add);
}
