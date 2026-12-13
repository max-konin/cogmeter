# A block with no name outside a method is named by the code it is written in.

get "/users" do
  list(User)
end

task :cleanup do
  sweep(1)
end

class Account
  scope :paid, -> { where(paid: true) }

  before_save do
    touch(:saved_at)
  end
end

# The block of `it` is a part of the block of `describe`, read with it.
describe "total" do
  it "adds lines" do
    expect(total(order)).to eq(3)
  end
end

HANDLER = lambda { |event| handle(event) }
