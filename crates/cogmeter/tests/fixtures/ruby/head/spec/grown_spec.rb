# A spec: left out unless --include-tests is passed.
describe "total" do
  it "totals an order" do
    order = sample(1)

    expect(total(order)).to eq(expected(1))
  end
end
