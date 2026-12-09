// An integration test: left out unless --include-tests is passed, and the
// test that covers `src/grown.rs`.
#[test]
fn totals_an_order() {
    let order = sample();

    assert_eq!(total(&order), expected());
}
