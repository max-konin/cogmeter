// One of each category on its own line, then the same under nesting.

fn linear(order: &mut Order) -> Money {
    order.total = price(order);
    order.count += 1;
    return order.total;
}

async fn suspended(client: &Client) -> bool {
    let reply = client.fetch().await;
    reply.ok && reply.fresh || reply.cached
}

fn nested(orders: &[Order]) {
    for order in orders {
        if order.paid {
            ship(order);
        }
    }
}
