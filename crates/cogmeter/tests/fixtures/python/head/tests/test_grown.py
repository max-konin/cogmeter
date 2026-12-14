# A test: left out unless --include-tests is passed.
def test_totals_an_order():
    order = sample()

    assert total(order) == expected()
